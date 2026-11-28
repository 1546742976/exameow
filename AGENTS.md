# Exameow

Exameow is a local question bank, practice and AI study app. Read [README.md](README.md) for local setup and build commands.

## Architecture

- **Platform routing.** The Vue app uses `frontend/src/api/index.ts` to call either Tauri IPC in `src-tauri/src/lib.rs` or the loopback-only Axum server in `packages/server`. The development proxy routes same-origin requests to the local server.
- **AI requests.** All calls go through `packages/core/src/ai/client.rs`. The client accepts loopback addresses, normalizes localhost to IPv4 loopback, and disables proxies and redirects. Configure a model on the same device. Apply the same rule to new AI entry points, including MCP.
- **Import.** CSV and XLS/XLSX use the existing column mapper. Word and PDF go through `frontend/src/utils/documentImport.ts`, using Mammoth, the bundled legacy Word reader, or PDF.js and local OCR. Both backends call the same document question extractor in `packages/core/src/exam/document.rs`. Keep imported questions in the preview until confirmed. Preserve old question bank source values when changing storage.
- **Storage.** Question banks, sessions and wrong questions use browser storage. Images use IndexedDB. AI settings are encrypted by `ConfigStore`. On mobile, inject the Tauri config path into the core instead of deriving it from environment variables.
- **AI output.** Render Markdown with `MarkdownText.vue`, the existing sanitization pipeline, and strict Mermaid security. Use bundled assets for runtime resources. The OCR setup script fetches assets for the build and the app loads only local copies.
- **MCP and CLI.** Read [MCP.md](MCP.md) when changing tool schemas, bridge handlers, loopback listeners, or CLI discovery. Rust owns the tool catalog. The Vue app registers stateful handlers by name.

## Verification

Run frontend type-check and build, then the relevant Cargo checks and tests. When changing import, exercise CSV/XLSX and the affected document formats through the practice page with a local mock model. Keep local packaging executable from source. Sync version fields only when explicitly releasing a version.
