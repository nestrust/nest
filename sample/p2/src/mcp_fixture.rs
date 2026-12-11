use nest_mcp::rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        AnnotateAble, CallToolResult, Content, GetPromptRequestParam, GetPromptResult,
        ListPromptsResult, ListResourcesResult, PaginatedRequestParam, Prompt, PromptMessage,
        PromptMessageRole, RawResource, ReadResourceRequestParam, ReadResourceResult,
        ResourceContents, ServerCapabilities, ServerInfo,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
};

#[derive(Clone)]
pub struct DemoMcp {
    tool_router: ToolRouter<Self>,
}

#[derive(schemars::JsonSchema, serde::Deserialize)]
struct Sku {
    sku: String,
}

#[tool_router]
impl DemoMcp {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Look up a demo order SKU")]
    async fn lookup(&self, Parameters(input): Parameters<Sku>) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![Content::text(format!(
            "{} is in stock",
            input.sku
        ))]))
    }
}

#[tool_handler]
impl ServerHandler for DemoMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("Order catalog demo".into()),
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
            ..Default::default()
        }
    }

    async fn list_resources(
        &self,
        _: Option<PaginatedRequestParam>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult {
            resources: vec![RawResource::new("catalog://readme", "Catalog").no_annotation()],
            next_cursor: None,
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParam,
        _: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, McpError> {
        if request.uri != "catalog://readme" {
            return Err(McpError::invalid_params("unknown resource", None));
        }
        Ok(ReadResourceResult {
            contents: vec![ResourceContents::text("catalog contents", request.uri)],
        })
    }

    async fn list_prompts(
        &self,
        _: Option<PaginatedRequestParam>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        Ok(ListPromptsResult {
            prompts: vec![Prompt::new(
                "summary",
                Some("Summarize the order catalog"),
                None,
            )],
            next_cursor: None,
        })
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParam,
        _: RequestContext<RoleServer>,
    ) -> Result<GetPromptResult, McpError> {
        if request.name != "summary" {
            return Err(McpError::invalid_params("unknown prompt", None));
        }
        Ok(GetPromptResult {
            description: None,
            messages: vec![PromptMessage::new_text(
                PromptMessageRole::User,
                "Summarize the catalog",
            )],
        })
    }
}
