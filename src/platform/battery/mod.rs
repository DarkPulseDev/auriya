//! Battery charge control (charge limit).

use anyhow::Result;

/// Apply a battery charge limit (0-100). Writes to sysfs charge_control_limit.
/// Returns Ok(()) on success, Err on failure.
pub fn apply_charge_limit(percent: u64) -> Result<()> {
    #[cfg(target_os = "android")]
    {
        let path = "/sys/class/power_supply/battery/charge_control_limit";
        let max_path = "/sys/class/power_supply/battery/charge_control_limit_max";
        let max = std::fs::read_to_string(max_path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(100);
        let clamped = percent.clamp(0, max as u64).min(max as u64);
        std::fs::write(path, clamped.to_string())
            .map_err(|e| anyhow::anyhow!("failed to write charge_control_limit: {e}"))?;
        tracing::info!(
            target: "auriya::battery",
            "Applied charge limit: {}% (max: {}%)",
            clamped,
            max
        );
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        tracing::debug!("[Host Mock] Applied charge limit: {}%", percent);
        Ok(())
    }
}

/// Read current battery charge limit from sysfs.
pub fn get_charge_limit() -> Option<u64> {
    #[cfg(target_os = "android")]
    {
        std::fs::read_to_string("/sys/class/power_supply/battery/charge_control_limit")
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
    }
    #[cfg(not(target_os = "android"))]
    {
        Some(0)
    }
}
