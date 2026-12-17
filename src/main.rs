use rmcp::{
    handler::server::wrapper::Parameters,
    tool,
    tool_router,
    transport::stdio,
    ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
struct WordCountRequest {
    /// The text to count words in.
    text: String,
}

#[derive(Clone)]
struct WordCountServer;

#[tool_router(server_handler)]
impl WordCountServer {
    #[tool(description = "Count the number of words in a block of text")]
    fn count_words(
        &self,
        Parameters(request): Parameters<WordCountRequest>,
    ) -> String {
        let count = request.text.split_whitespace().count();

        format!("Word count: {}", count)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = WordCountServer.serve(stdio()).await?;

    service.waiting().await?;

    Ok(())
}