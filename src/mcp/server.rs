use anyhow::Result;
use std::path::PathBuf;

pub async fn run_stdio(socket: PathBuf) -> Result<()> {
    // Verify daemon is reachable before starting MCP stdio transport.
    crate::ipc::client::status(&socket).await?;
    anyhow::bail!("MCP stdio bridge not fully implemented yet")
}
