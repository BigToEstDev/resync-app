# ReSync

Desktop app for syncing folders - Windows, macOS, Linux. Tauri 2 + React + TypeScript.

Decisions and plans live in the docs repo (`resync-docs`, `plan/`).

## Layout

- `src-tauri/` - the Tauri shell: typed commands, plugins, capabilities
- `crates/resync-core/` - the sync core, no Tauri
- `src/` - the UI: `app/` (composition root, router), `routes/`, `components/ui/`, `core/`,
  `features/<module>/{pres,domain,data}`

## Commands

```bash
npm install
npm run tauri dev       # development: Vite + debug build of Rust, the window
npm run tauri build     # release build and installers
npm run check           # tsc + eslint + prettier --check + vitest
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo test
```
