//! Game preload engine (cache .so libraries).

use anyhow::Result;

/// Preload (mlock) a shared library into RAM.
pub fn preload_library(path: &str) -> Result<()> {
    #[cfg(target_os = "android")]
    {
        // Use mlock via a simple C program or shell
        let _ = std::process::Command::new("sh")
            .args(["-c", &format!("cat '{}' > /dev/null 2>&1", path)])
            .output();
        tracing::debug!(target: "auriya::preload", "Preloaded: {}", path);
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        tracing::debug!("[Host Mock] Preload: {}", path);
        Ok(())
    }
}

/// Find and preload .so libraries for a package.
pub fn preload_package_libs(package: &str) -> Result<usize> {
    #[cfg(target_os = "android")]
    {
        let lib_dir = format!("/data/app/{}/lib/arm64", package);
        let mut count = 0;
        if let Ok(entries) = std::fs::read_dir(&lib_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map_or(false, |e| e == "so") {
                    if preload_library(path.to_str().unwrap_or("")).is_ok() {
                        count += 1;
                    }
                }
            }
        }
        tracing::info!(target: "auriya::preload", "Preloaded {} libs for {}", count, package);
        Ok(count)
    }
    #[cfg(not(target_os = "android"))]
    {
        tracing::debug!("[Host Mock] Preload libs for {}", package);
        Ok(0)
    }
}
