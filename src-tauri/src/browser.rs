use serde::Serialize;
use std::process::Command;

/// Browser detection result (informational only).
#[derive(Debug, Clone, Serialize)]
pub struct BrowserInfo {
    pub name: String,
    pub compatible: bool,
    pub privacy_rating: &'static str,
    pub notes: String,
}

/// Detect the user's default browser.
pub fn detect_browser() -> BrowserInfo {
    let browser_path = find_default_browser();

    if let Some(path) = browser_path {
        classify_browser(&path)
    } else {
        BrowserInfo {
            name: "No detectado".to_string(),
            compatible: false,
            privacy_rating: "Desconocida",
            notes: "No se pudo detectar el navegador principal. Puedes indicarlo manualmente.".to_string(),
        }
    }
}

fn find_default_browser() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        find_browser_windows()
    }
    #[cfg(target_os = "macos")]
    {
        find_browser_macos()
    }
    #[cfg(target_os = "linux")]
    {
        find_browser_linux()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        None
    }
}

#[cfg(target_os = "windows")]
fn find_browser_windows() -> Option<String> {
    let output = Command::new("cmd")
        .args([
            "/c",
            "reg",
            "query",
            "HKCU\\Software\\Microsoft\\Windows\\Shell\\Associations\\UrlAssociations\\https\\UserChoice",
            "/v",
            "Progid",
        ])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;
    // Output looks like: "    Progid    REG_SZ    ChromeHTML"
    let progid = stdout
        .lines()
        .find(|l| l.contains("Progid"))
        .and_then(|l| l.split_whitespace().last())
        .unwrap_or("");

    match progid {
        s if s.contains("Chrome") | s.contains("Google") => Some("chrome".to_string()),
        s if s.contains("Firefox") | s.contains("Mozilla") => Some("firefox".to_string()),
        s if s.contains("Brave") => Some("brave".to_string()),
        s if s.contains("Edge") => Some("edge".to_string()),
        s if s.contains("Opera") => Some("opera".to_string()),
        _ => {
            // Fallback: check common install paths
            let common = [
                r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
                r"C:\Program Files\Mozilla Firefox\firefox.exe",
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            ];
            for path in &common {
                if std::path::Path::new(path).exists() {
                    return Some(classify_from_path(path));
                }
            }
            None
        }
    }
}

#[cfg(target_os = "macos")]
fn find_browser_macos() -> Option<String> {
    let output = Command::new("defaults")
        .args(["read", "com.apple.LaunchServices/com.apple.launchservices.secure", "LSHandlers"])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;
    if stdout.contains("org.mozilla.firefox") {
        Some("firefox".to_string())
    } else if stdout.contains("com.brave.Browser") {
        Some("brave".to_string())
    } else if stdout.contains("com.google.Chrome") {
        Some("chrome".to_string())
    } else if stdout.contains("com.microsoft.edgemac") {
        Some("edge".to_string())
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn find_browser_linux() -> Option<String> {
    let output = Command::new("xdg-settings")
        .args(["get", "default-web-browser"])
        .output()
        .ok()?;

    let stdout = String::from_utf8(output.stdout).ok()?;
    let browser = stdout.trim().to_lowercase();

    if browser.contains("firefox") {
        Some("firefox".to_string())
    } else if browser.contains("brave") {
        Some("brave".to_string())
    } else if browser.contains("chrome") || browser.contains("chromium") {
        Some("chrome".to_string())
    } else {
        None
    }
}

fn classify_browser(browser: &str) -> BrowserInfo {
    let lower = browser.to_lowercase();
    match lower.as_str() {
        "brave" => BrowserInfo {
            name: "Brave".to_string(),
            compatible: true,
            privacy_rating: "Alta",
            notes: "Brave es una excelente opción para el ecosistema de IA local. Su asistente Leo puede configurarse para usar tu modelo local de Ollama.".to_string(),
        },
        "firefox" => BrowserInfo {
            name: "Firefox".to_string(),
            compatible: true,
            privacy_rating: "Alta",
            notes: "Firefox es compatible con el ecosistema de IA local. Considera Camoufox si necesitas máxima privacidad para agentes.".to_string(),
        },
        "chrome" => BrowserInfo {
            name: "Chrome".to_string(),
            compatible: true,
            privacy_rating: "Baja (telemetría Google)",
            notes: "Chrome es funcional pero tiene telemetría de Google. Brave o Firefox son mejores para privacidad.".to_string(),
        },
        "edge" => BrowserInfo {
            name: "Edge".to_string(),
            compatible: true,
            privacy_rating: "Baja (telemetría Microsoft)",
            notes: "Edge es funcional pero tiene telemetría de Microsoft. Brave o Firefox son mejores para privacidad.".to_string(),
        },
        "opera" => BrowserInfo {
            name: "Opera".to_string(),
            compatible: false,
            privacy_rating: "No testada",
            notes: "Opera no tiene compatibilidad testada con el ecosistema de IA local. Se recomienda Brave o Firefox.".to_string(),
        },
        _ => BrowserInfo {
            name: browser.to_string(),
            compatible: true,
            privacy_rating: "Desconocida",
            notes: "Navegador detectado pero no clasificado en la tabla de compatibilidad.".to_string(),
        },
    }
}

fn classify_from_path(path: &str) -> String {
    let lower = path.to_lowercase();
    if lower.contains("brave") { "brave" }
    else if lower.contains("firefox") { "firefox" }
    else if lower.contains("chrome") && !lower.contains("brave") { "chrome" }
    else if lower.contains("edge") || lower.contains("msedge") { "edge" }
    else { "unknown" }
    .to_string()
}
