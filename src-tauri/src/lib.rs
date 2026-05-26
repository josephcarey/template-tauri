// Business logic lives in TypeScript/Svelte — keep Rust minimal.
// Add Tauri commands here for OS-level access, file system, and IPC only.

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
