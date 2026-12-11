mod mcp_fixture;

#[tokio::main]
async fn main() -> Result<(), String> {
    if std::env::args().nth(1).as_deref() == Some("--stdio") {
        return nest_mcp::McpServer::new(mcp_fixture::DemoMcp::new())
            .serve_stdio()
            .await;
    }
    println!("Use --stdio to start the P2 demo MCP server");
    Ok(())
}
