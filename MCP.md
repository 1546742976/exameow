# Local Exameow MCP and CLI

MCP exposes question generation, explanations, question banks and practice to clients on this device. Tauri listens on loopback, by default at `http://127.0.0.1:5274/mcp` on desktop. The local web server exposes `/mcp` on its HTTP port. Desktop MCP settings show the active URL and let the user configure the port or disable the listener.

The `exameow` CLI has `status`, `start`, `tools`, and `call` commands. It discovers endpoints from `EXAMEOW_MCP_URL`, then the app's `mcp-url` file, then the saved or default port. Set an explicit address for the local web backend, for example `http://127.0.0.1:3000/mcp`.

```sh
exameow status
exameow tools
exameow call list_banks --json '{}'
```

Use `tools/list` or `exameow tools` for the current catalog. Tool definitions and schemas live in `packages/mcp/src/catalog.rs`. Stateless tools run in Rust. Question bank and practice tools require a connected app window, joined through `/api/mcp/session`. When tutoring, call `next_question` explicitly after reviewing a submitted answer.

AI tools use the app's local model configuration and `get_config` redacts the key. The bundled skill in [skills/exameow](skills/exameow/SKILL.md) documents the practice and generation workflows.
