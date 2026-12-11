#[path = "../src/mcp_fixture.rs"]
mod mcp_fixture;

use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use futures_util::TryStreamExt;
use nest_ai::{
    AiError, AiModule, AiOptions, AiService, get_ai_token,
    rig::{completion::ToolDefinition, tool::Tool},
};
use nest_core::{
    NestFactoryOptions,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata},
};
use nest_mcp::{McpHttpOptions, McpHttpTransport, McpModule, McpServer};
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParam, GetPromptRequestParam, ReadResourceRequestParam},
    transport::{StreamableHttpClientTransport, TokioChildProcess},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{num::NonZeroUsize, sync::Arc};

#[derive(Default)]
struct App;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn mcp_over_core_http_transport_and_stdio() {
    let mut meta = ModuleMetadata::new::<App>("McpApp");
    meta.imports
        .push(McpModule::for_root(mcp_fixture::DemoMcp::new()));
    let app = nest_platform_hyper::create(
        &ModuleDefinition::static_module(meta),
        NestFactoryOptions::default(),
    )
    .await
    .unwrap();
    let server = app
        .get(
            &nest_core::injector::instance_wrapper::InjectionToken::of::<
                McpServer<mcp_fixture::DemoMcp>,
            >(),
            None,
        )
        .unwrap()
        .one()
        .unwrap()
        .downcast::<McpServer<mcp_fixture::DemoMcp>>()
        .unwrap();
    let transport = Arc::new(McpHttpTransport::new(
        server.http_router(McpHttpOptions::default()).unwrap(),
        ([127, 0, 0, 1], 0).into(),
    ));
    app.connectMicroservice("mcp", transport.clone()).unwrap();
    app.startAllMicroservices().await.unwrap();
    let endpoint = format!("http://{}/mcp", transport.address().await.unwrap());

    let rejected = reqwest::Client::new()
        .post(&endpoint)
        .header("origin", "https://foreign.test")
        .send()
        .await
        .unwrap();
    assert_eq!(rejected.status(), 403);
    let client = ().serve(StreamableHttpClientTransport::from_uri(endpoint)).await.unwrap();
    assert_eq!(
        client.list_tools(None).await.unwrap().tools[0].name,
        "lookup"
    );
    let call = client
        .call_tool(CallToolRequestParam {
            name: "lookup".into(),
            arguments: Some(json!({"sku":"DESK"}).as_object().unwrap().clone()),
        })
        .await
        .unwrap();
    assert!(
        serde_json::to_string(&call)
            .unwrap()
            .contains("DESK is in stock")
    );
    assert_eq!(
        client.list_resources(None).await.unwrap().resources[0]
            .raw
            .uri,
        "catalog://readme"
    );
    let resource = client
        .read_resource(ReadResourceRequestParam {
            uri: "catalog://readme".into(),
        })
        .await
        .unwrap();
    assert!(
        serde_json::to_string(&resource)
            .unwrap()
            .contains("catalog contents")
    );
    assert_eq!(
        client.list_prompts(None).await.unwrap().prompts[0].name,
        "summary"
    );
    let prompt = client
        .get_prompt(GetPromptRequestParam {
            name: "summary".into(),
            arguments: None,
        })
        .await
        .unwrap();
    assert!(
        serde_json::to_string(&prompt)
            .unwrap()
            .contains("Summarize the catalog")
    );
    client.cancel().await.unwrap();
    app.close().await.unwrap();
    assert!(transport.address().await.is_none());

    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_nest-p2-demo"));
    child.arg("--stdio");
    let client = ().serve(TokioChildProcess::new(child).unwrap()).await.unwrap();
    let response = client
        .call_tool(CallToolRequestParam {
            name: "lookup".into(),
            arguments: Some(json!({"sku":"CHAIR"}).as_object().unwrap().clone()),
        })
        .await
        .unwrap();
    assert!(
        serde_json::to_string(&response)
            .unwrap()
            .contains("CHAIR is in stock")
    );
    client.cancel().await.unwrap();
}

#[derive(Debug, Deserialize, Serialize, schemars::JsonSchema, PartialEq)]
struct Extracted {
    count: u32,
}

struct Add;

#[derive(Deserialize)]
struct AddArgs {
    one: i32,
    two: i32,
}

impl Tool for Add {
    const NAME: &'static str = "add";
    type Error = std::io::Error;
    type Args = AddArgs;
    type Output = i32;

    async fn definition(&self, _: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.into(),
            description: "Add two integers".into(),
            parameters: json!({"type":"object","properties":{"one":{"type":"integer"},"two":{"type":"integer"}},"required":["one","two"]}),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        Ok(args.one + args.two)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_uses_real_http_provider_calls_for_text_stream_tools_and_embeddings() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}/v1", listener.local_addr().unwrap());
    let router = Router::new()
        .route("/v1/chat/completions", post(completion))
        .route("/v1/embeddings", post(embeddings));
    let provider = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let mut metadata = ModuleMetadata::new::<App>("AiApp");
    let ai = AiService::openai(
        "local-fixture",
        Some(&endpoint),
        AiOptions {
            concurrency: NonZeroUsize::MIN,
            max_output_tokens: 64,
            ..Default::default()
        },
    )
    .unwrap();
    metadata
        .imports
        .push(AiModule::for_root(Some("orders"), ai));
    let app = nest_core::NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(metadata),
        Default::default(),
    )
    .await
    .unwrap();
    let service = app
        .get(&get_ai_token(Some("orders")), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<AiService>()
        .unwrap();
    assert_eq!(
        service.generate_text("p2-test", "hello").await.unwrap(),
        "order summary"
    );
    let stream = service.stream_text("p2-test", "stream").await.unwrap();
    assert!(matches!(
        service.generate_text("p2-test", "busy").await,
        Err(AiError::Busy)
    ));
    let content = stream.try_collect::<Vec<_>>().await.unwrap().join("");
    assert_eq!(content, "hello orders");
    assert_eq!(
        service
            .embed(
                "text-embedding-3-small",
                vec!["desk".into(), "chair".into()]
            )
            .await
            .unwrap(),
        vec![vec![0.1, 0.2], vec![0.3, 0.4]]
    );
    assert_eq!(
        service
            .generate_with_tool("p2-test", "add", Add)
            .await
            .unwrap(),
        "sum is 42"
    );
    assert_eq!(
        service
            .generate_structured::<Extracted>("p2-test", "extract")
            .await
            .unwrap(),
        Extracted { count: 42 }
    );
    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_nest-p2-demo"));
    child.arg("--stdio");
    let mcp = ().serve(TokioChildProcess::new(child).unwrap()).await.unwrap();
    let advertised = mcp.list_tools(None).await.unwrap().tools.remove(0);
    let tool = nest_ai::McpTool::new(mcp.peer().clone(), advertised);
    assert_eq!(
        service
            .generate_with_tool("p2-test", "look up DESK", tool)
            .await
            .unwrap(),
        "SKU checked"
    );
    mcp.cancel().await.unwrap();
    app.close(None).await.unwrap();
    provider.abort();
}

async fn completion(headers: HeaderMap, Json(input): Json<Value>) -> Response {
    assert_eq!(headers[header::AUTHORIZATION], "Bearer local-fixture");
    assert_eq!(input["model"], "p2-test");
    assert_eq!(input["max_completion_tokens"], 64);
    if input["stream"] == true {
        let chunks = ["hello ", "orders"].map(|text| {
            let delta = json!({"id":"chunk-1","object":"chat.completion.chunk","created":1,"model":"p2-test",
                "choices":[{"index":0,"delta":{"role":"assistant","content":text},"finish_reason":null}]});
            format!("data: {delta}\n\n")
        });
        return (
            [(header::CONTENT_TYPE, "text/event-stream")],
            chunks.join("") + "data: [DONE]\n\n",
        )
            .into_response();
    }
    let messages = input["messages"].as_array().unwrap();
    if messages.iter().any(|message| {
        message["role"] == "tool" && message.to_string().contains("DESK is in stock")
    }) {
        return Json(completion_message(
            json!({"role":"assistant","content":"SKU checked"}),
            "stop",
        ))
        .into_response();
    }
    if messages
        .iter()
        .any(|message| message["role"] == "tool" && message.to_string().contains("42"))
    {
        return Json(completion_message(
            json!({"role":"assistant","content":"sum is 42"}),
            "stop",
        ))
        .into_response();
    }
    if let Some(name) = input["tools"][0]["function"]["name"].as_str() {
        let arguments = if name == "add" {
            json!({"one":20,"two":22})
        } else if name == "lookup" {
            json!({"sku":"DESK"})
        } else {
            json!({"count":42})
        };
        return Json(completion_message(json!({"role":"assistant","content":null,"tool_calls":[
            {"id":"call-1","type":"function","function":{"name":name,"arguments":arguments.to_string()}}]}), "tool_calls"))
            .into_response();
    }
    Json(completion_message(
        json!({"role":"assistant","content":"order summary"}),
        "stop",
    ))
    .into_response()
}

fn completion_message(message: Value, finish: &str) -> Value {
    json!({"id":"response-1","object":"chat.completion","created":1,"model":"p2-test",
        "choices":[{"index":0,"message":message,"finish_reason":finish}],
        "usage":{"prompt_tokens":1,"completion_tokens":2,"total_tokens":3}})
}

async fn embeddings(headers: HeaderMap, Json(input): Json<Value>) -> Response {
    assert_eq!(headers[header::AUTHORIZATION], "Bearer local-fixture");
    assert_eq!(input["input"], json!(["desk", "chair"]));
    (StatusCode::OK, Json(json!({"object":"list","model":"text-embedding-3-small","data":[
        {"object":"embedding","index":0,"embedding":[0.1,0.2]}, {"object":"embedding","index":1,"embedding":[0.3,0.4]}],
        "usage":{"prompt_tokens":2,"total_tokens":2}}))).into_response()
}
