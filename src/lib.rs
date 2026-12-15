//! true — always succeeds.
#![forbid(unsafe_code)]

/// Always succeeds; ignores all arguments.
pub fn run(_args: &[String]) -> i32 {
    0
}

/// Whether LC_MESSAGES resolves to an English locale. GNU suppresses
/// the --help "Report any translation bugs" line for en_* locales only.
/// Uses `locale` so invalid locale names fall back to "C" exactly like
/// setlocale(LC_ALL, "").
pub fn lc_messages_is_en() -> bool {
    use std::sync::OnceLock;
    static EN: OnceLock<bool> = OnceLock::new();
    *EN.get_or_init(|| {
        let Ok(out) = std::process::Command::new("locale")
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
        else {
            return false;
        };
        if !out.status.success() {
            return false;
        }
        let s = String::from_utf8_lossy(&out.stdout);
        s.lines().any(|l| {
            l.strip_prefix("LC_MESSAGES=")
                .map(|v| v.trim().trim_matches('"').starts_with("en_"))
                .unwrap_or(false)
        })
    })
}
