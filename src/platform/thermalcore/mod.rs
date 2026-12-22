//! Thermalcore - gradual thermal management (from AZenith).


/// Thermal zone reading.
#[derive(Debug, Clone)]
pub struct ThermalReading {
    pub zone: String,
    pub temp_mc: i64, // millidegrees Celsius
}

/// Read all thermal zones.
pub fn read_thermal_zones() -> Vec<ThermalReading> {
    #[cfg(target_os = "android")]
    {
        let mut result = Vec::new();
        let zones_dir = "/sys/class/thermal";
        if let Ok(entries) = std::fs::read_dir(zones_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("thermal_zone") {
                    continue;
                }
                let temp_path = format!("{}/temp", entry.path().display());
                if let Ok(temp_str) = std::fs::read_to_string(&temp_path) {
                    if let Ok(temp) = temp_str.trim().parse::<i64>() {
                        let type_path = format!("{}/type", entry.path().display());
                        let zone_type = std::fs::read_to_string(&type_path)
                            .map(|s| s.trim().to_string())
                            .unwrap_or_else(|_| name.clone());
                        result.push(ThermalReading {
                            zone: zone_type,
                            temp_mc: temp,
                        });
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

/// Get the maximum temperature across all zones (in degrees Celsius).
pub fn max_temp_c() -> Option<f64> {
    let zones = read_thermal_zones();
    zones.iter().map(|z| z.temp_mc as f64 / 1000.0).fold(None, |acc, t| {
        Some(acc.map_or(t, |a: f64| a.max(t)))
    })
}

/// Gradual thermal scaling: returns a frequency multiplier (0.0-1.0)
/// based on current temperature. Smoother than step-down throttling.
pub fn gradual_scale_factor(current_temp_c: f64, threshold_c: f64, hysteresis_c: f64) -> f64 {
    if current_temp_c < threshold_c - hysteresis_c {
        1.0 // full speed
    } else if current_temp_c >= threshold_c {
        0.5 // throttled
    } else {
        // Linear interpolation between threshold-hysteresis and threshold
        let range = hysteresis_c;
        let over = current_temp_c - (threshold_c - hysteresis_c);
        1.0 - (over / range) * 0.5
    }
}
