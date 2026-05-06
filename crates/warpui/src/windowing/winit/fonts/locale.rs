//! System locale detection for font fallback.
//!
//! Detects the user's system language so that font APIs can include
//! appropriate CJK (or other script) fonts in fallback chains.
//! Falls back to "en-US" / "en" if detection fails, preserving existing behavior.

use std::sync::OnceLock;

/// Returns the detected system locale in BCP 47 format (e.g., "zh-CN", "ja-JP", "en-US").
/// Result is cached after first call. Falls back to "en-US" if detection fails.
pub fn system_locale() -> &'static str {
    static LOCALE: OnceLock<String> = OnceLock::new();
    LOCALE.get_or_init(|| detect_locale().unwrap_or_else(|| "en-US".to_string()))
}

/// Returns the primary language subtag suitable for cosmic_text's locale parameter.
/// e.g., "zh", "ja", "ko", "en"
pub fn system_language() -> &'static str {
    static LANG: OnceLock<String> = OnceLock::new();
    LANG.get_or_init(|| {
        system_locale()
            .split(['-', '_'])
            .next()
            .unwrap_or("en")
            .to_string()
    })
}

/// Returns a list of language tags for font cascade/fallback purposes.
/// Always includes "en" to ensure English font coverage.
/// Example: for a zh-CN locale, returns ["zh", "en"].
#[allow(dead_code)]
pub fn system_languages_for_cascade() -> &'static [String] {
    static LANGS: OnceLock<Vec<String>> = OnceLock::new();
    LANGS.get_or_init(|| {
        let primary = system_language();
        let mut langs = Vec::with_capacity(2);
        if primary != "en" {
            langs.push(primary.to_string());
        }
        langs.push("en".to_string());
        langs
    })
}

#[cfg(target_os = "windows")]
fn detect_locale() -> Option<String> {
    // Try Windows Registry first: HKCU\Control Panel\International\LocaleName
    // Contains BCP 47 locale like "zh-CN", "en-US", "ja-JP"
    detect_from_registry().or_else(detect_from_env)
}

#[cfg(target_os = "windows")]
fn detect_from_registry() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let intl_key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Control Panel\\International")
        .ok()?;
    let locale_name: String = intl_key.get_value("LocaleName").ok()?;

    if locale_name.is_empty() {
        return None;
    }

    Some(locale_name)
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn detect_locale() -> Option<String> {
    detect_from_env()
}

#[cfg(target_os = "macos")]
fn detect_locale() -> Option<String> {
    detect_from_env()
}

// Fallback for WASM and other targets
#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
)))]
fn detect_locale() -> Option<String> {
    detect_from_env()
}

/// Parse POSIX locale from environment variables.
/// "zh_CN.UTF-8" -> "zh-CN", "en_US.UTF-8" -> "en-US"
fn detect_from_env() -> Option<String> {
    let raw = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_CTYPE"))
        .or_else(|_| std::env::var("LANG"))
        .ok()?;

    parse_posix_locale(&raw)
}

/// Converts a POSIX locale string to BCP 47 format.
/// "zh_CN.UTF-8" -> "zh-CN"
/// "en_US.UTF-8" -> "en-US"
/// "C" / "POSIX" -> None
fn parse_posix_locale(raw: &str) -> Option<String> {
    // Strip encoding suffix: "zh_CN.UTF-8" -> "zh_CN"
    let without_encoding = raw.split('.').next()?;
    // Strip modifier: "sr_RS@latin" -> "sr_RS"
    let without_modifier = without_encoding.split('@').next()?;

    if without_modifier.is_empty() || without_modifier == "C" || without_modifier == "POSIX" {
        return None;
    }

    // Convert underscore to hyphen: "zh_CN" -> "zh-CN"
    Some(without_modifier.replace('_', "-"))
}

#[cfg(test)]
#[path = "locale_tests.rs"]
mod tests;
