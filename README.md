# ClipWake

ClipWake (`clipwake` / `cw`) is a local-first Linux daemon that captures clipboard, window-focus, and scratchpad context for MCP clients.

## Milestone 1 status

- KDE Plasma-first Linux adapters behind a common interface
- Generic Wayland/X11 best-effort stubs/capability reporting
- SQLite + FTS5 local store (ephemeral or in-memory mode)
- Privacy pipeline: denylist, secret redaction/mask/drop, size limits
- Scratchpad markdown files with watcher/indexing
- UDS IPC + CLI: `cw daemon`, `cw status`, `cw clear`, `cw pad push`
- MCP bridge planned for Milestone 2

## Commands

```bash
cw daemon                 # start local daemon
cw status                 # show store/capability status (requires daemon)
cw clear --clipboard      # clear clipboard items (requires daemon)
cw clear --windows        # clear window events (requires daemon)
cw clear --scratchpads    # clear scratchpad index entries (requires daemon)
cw clear                  # clear all (requires daemon)
cw pad push <name>        # write stdin to scratchpad markdown file
cw mcp                    # planned for Milestone 2
```

## Runtime paths

- Config: `~/.config/clipwake/config.toml` (or platform config dir)
- Socket: `$XDG_RUNTIME_DIR/clipwake.sock` (override with `CLIPWAKE_SOCKET`)
- Scratchpads: `~/.local/share/clipwake/scratchpads/` by default
- Data/DB: platform data dir, e.g. `~/.local/share/clipwake/clipwake.db`

## Development

```bash
cargo test -q
cargo run -- --help
```
