use std::path::PathBuf;

/// Returns the assets/tts directory whether running via `cargo run` or as a release binary.
pub fn tts_assets_dir() -> PathBuf {
    // In debug/dev builds, use the project root via CARGO_MANIFEST_DIR
    #[cfg(debug_assertions)]
    {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/tts")
    }

    // In release builds, look relative to the executable
    #[cfg(not(debug_assertions))]
    {
        std::env::current_exe()
            .expect("Failed to get executable path")
            .parent()
            .expect("Executable has no parent directory")
            .join("assets/tts")
    }
}
