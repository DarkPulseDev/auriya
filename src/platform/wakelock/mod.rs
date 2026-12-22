//! Wake lock monitoring.


/// Read active wake locks from /sys/kernel/debug/wakeup_sources.
/// Returns a list of (name, active_count, wakeup_count) tuples.
pub fn read_wakelocks() -> Vec<(String, u64, u64)> {
    #[cfg(target_os = "android")]
    {
        let mut result = Vec::new();
        // Try /sys/kernel/debug/wakeup_sources first
        if let Ok(content) = std::fs::read_to_string("/sys/kernel/debug/wakeup_sources") {
            for line in content.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    let name = parts[0].to_string();
                    let active = parts[1].parse::<u64>().unwrap_or(0);
                    let wakeup = parts[2].parse::<u64>().unwrap_or(0);
                    if active > 0 || wakeup > 0 {
                        result.push((name, active, wakeup));
                    }
                }
            }
        }
        // Fallback: /proc/wakelocks
        if result.is_empty() {
            if let Ok(content) = std::fs::read_to_string("/proc/wakelocks") {
                for line in content.lines().skip(1) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 4 {
                        let name = parts[0].trim_matches('"').to_string();
                        let active = parts[2].parse::<u64>().unwrap_or(0);
                        let wakeup = parts[3].parse::<u64>().unwrap_or(0);
                        if active > 0 || wakeup > 0 {
                            result.push((name, active, wakeup));
                        }
                    }
                }
            }
        }
        result
    }
    #[cfg(not(target_os = "android"))]
    {
        Vec::new()
    }
}

/// Count active (held) wake locks.
pub fn count_active_wakelocks() -> usize {
    read_wakelocks().iter().filter(|(_, active, _)| *active > 0).count()
}

/// Log a warning if too many wake locks are active.
pub fn check_wakelock_leak(threshold: usize) -> bool {
    let count = count_active_wakelocks();
    if count > threshold {
        tracing::warn!(
            target: "auriya::wakelock",
            "Wake lock leak detected: {} active wake locks (threshold: {})",
            count,
            threshold
        );
        true
    } else {
        false
    }
}
