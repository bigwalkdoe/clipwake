use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "cw", version, about = "ClipWake - local context daemon for MCP clients")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the background indexing daemon
    Daemon,
    /// Run the stdio MCP bridge connected to the local daemon store
    Mcp,
    /// Print active store stats and current context summary
    Status,
    /// Scratchpad commands
    Pad(PadArgs),
    /// Purge stored context
    Clear(ClearArgs),
}

#[derive(Debug, Args)]
pub struct PadArgs {
    #[command(subcommand)]
    pub command: PadCommand,
}

#[derive(Debug, Subcommand)]
pub enum PadCommand {
    /// Read stdin and write/replace a named scratchpad
    Push {
        /// Scratchpad name (alphanumeric and hyphens)
        name: String,
    },
}

#[derive(Debug, Args, Default)]
pub struct ClearArgs {
    /// Clear clipboard history
    #[arg(long)]
    pub clipboard: bool,
    /// Clear window focus trail
    #[arg(long)]
    pub windows: bool,
    /// Clear scratchpads
    #[arg(long)]
    pub scratchpads: bool,
}

pub fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Command::Daemon => anyhow::bail!("daemon not implemented in Milestone 1 yet"),
        Command::Mcp => anyhow::bail!("MCP bridge not implemented in Milestone 1; planned for Milestone 2"),
        Command::Status => anyhow::bail!("status not implemented yet"),
        Command::Pad(PadArgs { command }) => match command {
            PadCommand::Push { .. } => anyhow::bail!("pad push not implemented yet"),
        },
        Command::Clear(_) => anyhow::bail!("clear not implemented yet"),
    }
}
