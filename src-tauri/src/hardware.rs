use serde::Serialize;
use std::process::Command;

/// Classification of hardware capability for model recommendations.
#[derive(Debug, Clone, Serialize)]
pub enum HardwareProfile {
    CpuOnly,
    ConsumerGpu,
    ProsumerGpu,
    PowerUser,
}

impl HardwareProfile {
    /// Returns the key used to look up recommendations in the model table JSON.
    /// This is the authoritative key — both Rust and JSON must use the same.
    pub fn to_display_key(&self) -> &'static str {
        match self {
            HardwareProfile::CpuOnly => "CpuOnly",
            HardwareProfile::ConsumerGpu => "ConsumerGpu",
            HardwareProfile::ProsumerGpu => "ProsumerGpu",
            HardwareProfile::PowerUser => "PowerUser",
        }
    }

    /// Returns a human-readable label for the profile.
    pub fn label(&self) -> &'static str {
        match self {
            HardwareProfile::CpuOnly => "CPU Only",
            HardwareProfile::ConsumerGpu => "Consumer GPU",
            HardwareProfile::ProsumerGpu => "Prosumer GPU",
            HardwareProfile::PowerUser => "Power User",
        }
    }
}

/// Hardware information collected from the system.
#[derive(Debug, Clone, Serialize)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub ram_gb: f64,
    pub gpu_name: String,
    pub vram_gb: f64,
    pub profile: HardwareProfile,
    /// Human-readable profile label — sent to frontend so JS doesn't need to map enum variants.
    pub profile_label: String,
}

/// Detect hardware using sysinfo + OS-specific GPU detection.
pub fn detect_hardware() -> HardwareInfo {
    use sysinfo::System;

    let mut sys = System::new_all();
    sys.refresh_all();

    // CPU
    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string());
    let cpu_cores = sys.cpus().len();

    // RAM
    let ram_gb = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;

    // GPU
    let (gpu_name, vram_gb) = detect_gpu();

    // Profile
    let profile = classify_profile(&gpu_name, vram_gb, cpu_cores);

    let profile_label = profile.label().to_string();

    HardwareInfo {
        cpu_name,
        cpu_cores,
        ram_gb,
        gpu_name,
        vram_gb,
        profile,
        profile_label,
    }
}

fn detect_gpu() -> (String, f64) {
    // Try NVIDIA first
    if let Some((name, vram)) = detect_nvidia_gpu() {
        return (name, vram);
    }

    // Fallback: try OS-specific methods
    #[cfg(target_os = "macos")]
    {
        if let Some((name, vram)) = detect_macos_gpu() {
            return (name, vram);
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Some((name, vram)) = detect_windows_gpu_wmic() {
            return (name, vram);
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Some((name, vram)) = detect_linux_gpu_lspci() {
            return (name, vram);
        }
    }

    // Nothing detected → CPU only
    ("No se detectó GPU".to_string(), 0.0)
}

fn detect_nvidia_gpu() -> Option<(String, f64)> {
    let output = Command::new("nvidia-smi")
        .args(["--query-gpu=name,memory.total", "--format=csv,noheader"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8(output.stdout).ok()?;
    let line = stdout.lines().next()?;
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() < 2 {
        return None;
    }

    let name = parts[0].trim().to_string();
    let vram_str = parts[1].trim().to_lowercase().replace("mib", "").trim().to_string();
    let vram_mib: f64 = vram_str.parse().ok()?;
    let vram_gb = vram_mib / 1024.0;

    Some((name, vram_gb))
}

#[cfg(target_os = "macos")]
fn detect_macos_gpu() -> Option<(String, f64)> {
    let output = Command::new("system_profiler")
        .args(["SPDisplaysDataType"])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut name = String::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(stripped) = trimmed.strip_prefix("Chipset Model:") {
            name = stripped.trim().to_string();
        }
    }

    if name.is_empty() {
        return None;
    }

    // Apple Silicon: unified memory, approximate
    let ram = detect_macos_total_ram();
    // Apple Silicon typically shares ~75% of RAM as "VRAM"
    Some((name, ram * 0.75))
}

#[cfg(target_os = "macos")]
fn detect_macos_total_ram() -> f64 {
    let output = Command::new("sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok();
    if let Some(out) = output {
        if let Ok(s) = String::from_utf8(out.stdout) {
            if let Ok(bytes) = s.trim().parse::<f64>() {
                return bytes / 1024.0 / 1024.0 / 1024.0;
            }
        }
    }
    0.0
}

#[cfg(target_os = "windows")]
fn detect_windows_gpu_wmic() -> Option<(String, f64)> {
    let output = Command::new("wmic")
        .args(["path", "win32_VideoController", "get", "name,AdapterRAM", "/format:csv"])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;

    for line in stdout.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() < 3 {
            continue;
        }
        let name_raw = parts[1].trim().to_string();
        // Skip Microsoft Basic Display Adapter
        if name_raw.to_lowercase().contains("microsoft") || name_raw.to_lowercase().contains("basic") {
            continue;
        }
        // wmic sometimes puts the AdapterRAM value in the name column
        // Skip lines where "name" is actually a number (AdapterRAM leaked into wrong column)
        if name_raw.parse::<f64>().is_ok() {
            continue;
        }
        let name = name_raw;
        let vram_bytes: f64 = parts[2].trim().parse().unwrap_or(0.0);
        let vram_gb = vram_bytes / 1024.0 / 1024.0 / 1024.0;
        if vram_gb < 0.1 {
            // Integrated Intel/AMD graphics with no dedicated VRAM
            return Some((format!("{} (integrated)", name), 0.0));
        }
        return Some((name, vram_gb));
    }

    None
}

#[cfg(target_os = "linux")]
fn detect_linux_gpu_lspci() -> Option<(String, f64)> {
    let output = Command::new("lspci")
        .args(["-v"])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;
    let mut name = String::new();

    for line in stdout.lines() {
        let lower = line.to_lowercase();
        if lower.contains("vga") || lower.contains("3d") || lower.contains("display") {
            if let Some(idx) = line.find(':') {
                let after = &line[idx + 1..];
                if let Some(colon2) = after.find(':') {
                    name = after[colon2 + 1..].trim().to_string();
                } else {
                    name = after.trim().to_string();
                }
            }
        }
    }

    if name.is_empty() {
        return None;
    }

    // Try AMD ROCm first (if rocm-smi is available)
    if let Some(vram) = detect_linux_amd_vram() {
        return Some((name, vram));
    }

    // Try Intel via /sys/class/drm
    if let Some(vram) = detect_linux_intel_vram() {
        return Some((name, vram));
    }

    // Last resort: educated guess based on GPU name
    let lower = name.to_lowercase();
    if lower.contains("amd") || lower.contains("radeon") || lower.contains("rx") {
        // Modern AMD GPUs typically have at least 4 GB
        if lower.contains("rx 500") || lower.contains("rx 600") {
            return Some((name, 4.0));
        }
        if lower.contains("rx 700") || lower.contains("7900") || lower.contains("radeon pro") {
            return Some((name, 12.0));
        }
        return Some((name, 8.0));
    }
    if lower.contains("intel") && (lower.contains("arc") || lower.contains("xe")) {
        if lower.contains("a770") || lower.contains("a750") {
            return Some((name, 8.0));
        }
        return Some((name, 6.0));
    }

    // Generic fallback
    Some((name, 4.0))
}

#[cfg(target_os = "linux")]
fn detect_linux_amd_vram() -> Option<f64> {
    let output = Command::new("rocm-smi")
        .args(["--showmeminfo", "vram", "--csv", "--nocolor"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    for line in stdout.lines() {
        if line.contains("VRAM Size") || line.contains("vram_size") {
            let parts: Vec<&str> = line.split(',').collect();
            if let Some(val) = parts.last() {
                let cleaned = val.trim().to_lowercase().replace("gb", "").replace("\"", "").trim().to_string();
                if let Ok(vram) = cleaned.parse::<f64>() {
                    return Some(vram);
                }
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn detect_linux_intel_vram() -> Option<f64> {
    // Intel integrated GPUs report VRAM via /sys/class/drm/.../gt_cur_freq_info
    // Discrete Arc GPUs might report via sysfs
    let drm_base = std::path::Path::new("/sys/class/drm");
    if let Ok(entries) = std::fs::read_dir(drm_base) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with("renderD") {
                let mem_info = entry.path().join("l3bank_size_gpu");
                // Try different known sysfs vram paths
                for sys_path in &["gt_cur_freq_info", "gt_max_freq", "gt_boost_freq"] {
                    continue; // Not vram indicators, skip
                }
            }
        }
    }
    None
}

fn classify_profile(gpu_name: &str, vram_gb: f64, _cpu_cores: usize) -> HardwareProfile {
    let lower = gpu_name.to_lowercase();

    // NVIDIA
    let is_nvidia = lower.contains("nvidia");
    let is_rtx = lower.contains("rtx");
    let is_gforce = lower.contains("geforce");
    let is_quadro = lower.contains("quadro");

    // AMD
    let is_amd = lower.contains("amd") || lower.contains("radeon");

    // Apple Silicon
    let is_apple = lower.contains("apple") || lower.contains("m1") || lower.contains("m2") || lower.contains("m3") || lower.contains("m4");

    // Intel Arc
    let is_arc = lower.contains("arc") && lower.contains("intel");

    // Integrated Intel (HD Graphics, UHD, Iris Xe — not Arc)
    let is_intel_integrated = lower.contains("intel") && !is_arc && (lower.contains("hd graphics")
        || lower.contains("uhd graphics")
        || lower.contains("iris")
        || lower.contains("integrated"));

    #[expect(clippy::if_same_then_else, reason = "distinct GPU vendors, same profile tier")]
    if is_nvidia && is_rtx && vram_gb >= 16.0 {
        HardwareProfile::PowerUser
    } else if is_nvidia && is_rtx && vram_gb >= 8.0 {
        HardwareProfile::ProsumerGpu
    } else if is_nvidia && is_gforce && vram_gb >= 6.0 {
        HardwareProfile::ConsumerGpu
    } else if is_nvidia && is_quadro && vram_gb >= 8.0 {
        HardwareProfile::ProsumerGpu
    } else if is_amd && vram_gb >= 12.0 {
        HardwareProfile::ProsumerGpu
    } else if is_amd && vram_gb >= 6.0 {
        HardwareProfile::ConsumerGpu
    } else if is_apple && vram_gb >= 48.0 {
        HardwareProfile::PowerUser
    } else if is_apple && vram_gb >= 16.0 {
        HardwareProfile::ProsumerGpu
    } else if is_apple && vram_gb >= 8.0 {
        HardwareProfile::ConsumerGpu
    } else if is_arc && vram_gb >= 8.0 {
        HardwareProfile::ConsumerGpu
    } else if is_intel_integrated && vram_gb < 1.0 {
        // Integrated Intel graphics with no dedicated VRAM → CPU Only
        HardwareProfile::CpuOnly
    } else if vram_gb > 0.0 {
        HardwareProfile::ConsumerGpu
    } else {
        HardwareProfile::CpuOnly
    }
}
