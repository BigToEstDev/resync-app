fn main() {
    // The window icon is embedded by tauri-build; re-run when `npm run icons` regenerates it.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
