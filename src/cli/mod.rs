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
            PadCommand::Push { name } => push_pad(&name),
        },
        Command::Clear(_) => anyhow::bail!("clear not implemented yet"),
    }
}

fn push_pad(name: &str) -> anyhow::Result<()> {
    if !is_valid_pad_name(name) {
        anyhow::bail!("invalid scratchpad name '{name}': use only [A-Za-z0-9-]");
    }
    let dir = scratchpad_dir()?;
    std::fs::create_dir_all(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    }
    let mut content = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut content)?;
    let path = dir.join(format!("{name}.md"));
    let tmp = dir.join(format!(".{name}.md.tmp"));
    std::fs::write(&tmp, content.as_bytes())?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

fn is_valid_pad_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn scratchpad_dir() -> anyhow::Result<std::path::PathBuf> {
    if let Ok(dir) = std::env::var("CLIPWAKE_SCRATCHPAD_DIR") {
        return Ok(std::path::PathBuf::from(dir));
    }
    let cfg = crate::config::Config::load(crate::runtime::default_config_path())?;
    let dir = cfg.scratchpad.directory;
    if let Some(stripped) = dir.strip_prefix("~/") {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        return Ok(std::path::PathBuf::from(home).join(stripped));
    }
    Ok(std::path::PathBuf::from(dir))
}
