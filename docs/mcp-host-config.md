# ClipWake MCP Host Configuration

ClipWake Milestone 2 exposes a stdio MCP bridge via `cw mcp`. The bridge connects to the local ClipWake daemon over `$XDG_RUNTIME_DIR/clipwake.sock` (or `CLIPWAKE_SOCKET`).

## Prerequisites

- Start the daemon: `cw daemon`
- Ensure `cw` is on `PATH` for the MCP host process.

If the daemon is not running, `cw mcp` exits with an actionable error telling you to start `cw daemon`.

## MCP Resources

- `clipwake://now` - current context snapshot (JSON)
- `clipwake://clipboard/recent` - recent clipboard items (JSON)
- `clipwake://windows/trail` - recent window focus trail (JSON)
- `clipwake://scratchpad/{name}` - named scratchpad content

## MCP Tools

- `search_context(query, source_type?, since_minutes?)` - full-text search across clipboard/window/scratchpad context. `source_type`: `all|clipboard|window|scratchpad`.
- `get_clipboard_item(id)` - fetch a clipboard item by ID. For image items, metadata is always returned; `bytes_available`/`image_base64` are only available when in-memory bytes are cached (Milestone 2 reports unavailable when not cached).
- `write_scratchpad(name, content)` - create/replace a named scratchpad.
- `clear_context(scope?)` - clear context. `scope`: `all|clipboard|windows|scratchpads`.

## Example Host Configs

### Claude Desktop / generic stdio MCP config

```json
{
  "mcpServers": {
    "clipwake": {
      "command": "cw",
      "args": ["mcp"]
    }
  }
}
```

### Cursor / OpenCode-style stdio config

```json
{
  "mcp": {
    "servers": {
      "clipwake": {
        "type": "stdio",
        "command": "cw",
        "args": ["mcp"]
      }
    }
  }
}
```

Adjust the config shape to match your host's MCP schema; the important part is running `cw mcp` as a stdio MCP server.
