//! Background app suspension (freeze dormant services via cgroups).

use anyhow::Result;

/// Freeze a process by PID using cgroup freezer.
/// Returns Ok(()) on success.
pub fn freeze_process(pid: i32) -> Result<()> {
    #[cfg(target_os = "android")]
    {
        // Try cgroup freezer (Android 11+)
        let paths = [
            format!("/sys/fs/cgroup/freezer/{}/cgroup.freeze", pid),
            format!("/dev/cpuset/background/cgroup.freeze"),
        ];
        for path in &paths {
            if std::path::Path::new(path).exists() {
                if std::fs::write(path, "1").is_ok() {
                    tracing::debug!(target: "auriya::background", "Froze PID {} via {}", pid, path);
                    return Ok(());
                }
            }
        }
        // Fallback: SIGSTOP
        let _ = std::process::Command::new("kill")
            .args(["-STOP", &pid.to_string()])
            .output();
        tracing::debug!(target: "auriya::background", "Froze PID {} via SIGSTOP", pid);
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        tracing::debug!("[Host Mock] Freeze PID {}", pid);
        Ok(())
    }
}

/// Thaw (unfreeze) a process by PID.
pub fn thaw_process(pid: i32) -> Result<()> {
    #[cfg(target_os = "android")]
    {
        let paths = [
            format!("/sys/fs/cgroup/freezer/{}/cgroup.freeze", pid),
            format!("/dev/cpuset/background/cgroup.freeze"),
        ];
        for path in &paths {
            if std::path::Path::new(path).exists() {
                if std::fs::write(path, "0").is_ok() {
                    tracing::debug!(target: "auriya::background", "Thawed PID {} via {}", pid, path);
                    return Ok(());
                }
            }
        }
        let _ = std::process::Command::new("kill")
            .args(["-CONT", &pid.to_string()])
            .output();
        tracing::debug!(target: "auriya::background", "Thawed PID {} via SIGCONT", pid);
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        tracing::debug!("[Host Mock] Thaw PID {}", pid);
        Ok(())
    }
}

/// Check if background suspension is supported on this device.
pub fn is_supported() -> bool {
    #[cfg(target_os = "android")]
    {
        std::path::Path::new("/sys/fs/cgroup/freezer").exists()
            || std::path::Path::new("/dev/cpuset/background").exists()
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}
