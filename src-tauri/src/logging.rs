//! Where the log lines of the app and the core go.
//!
//! Debug builds: stderr, the console of `npm run tauri dev`. Our crates log from debug up, the rest
//! (tauri, the webview) from warn. `RUST_LOG` overrides the filter without a rebuild.
//!
//! Release builds: no logger at all, nothing is written anywhere. The ceiling is also compiled in through
//! `log/release_max_level_warn` (Cargo.toml).

#[cfg(debug_assertions)]
pub fn install() {
    const DEFAULT_FILTER: &str = "warn,resync_core=debug,resync_app_lib=debug";

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(DEFAULT_FILTER))
        .init();
}

#[cfg(not(debug_assertions))]
pub fn install() {}
