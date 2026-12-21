use laravel::console::{Console, command};

use crate::mcp;
use crate::models::JobApplication;

/// Serve the tracker to an AI assistant over the Model Context Protocol, on standard input and output.
#[command("mcp:serve", long_running)]
pub async fn serve_mcp(console: &mut Console) -> laravel::Result<u8> {
    // Assistants start this from wherever they happen to be, and then nothing works. Say why, up front...
    if JobApplication::query().exists().await.is_err() {
        console.error(
            "The tracker's database can't be opened. Start `mcp:serve` from the tracker's own folder, the one that holds `.env` and `storage/`.",
        );

        return Ok(1);
    }

    mcp::serve().await?;

    Ok(0)
}
