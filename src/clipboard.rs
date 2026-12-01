use zeroize::Zeroizing;

use crate::crypto;

pub struct Clipboard {
    inner: Option<arboard::Clipboard>,
    pub error: Option<String>,
}

impl Clipboard {
    pub fn new() -> Self {
        match arboard::Clipboard::new() {
            Ok(c) => Clipboard { inner: Some(c), error: None },
            Err(e) => Clipboard { inner: None, error: Some(e.to_string()) },
        }
    }

    pub fn isolation() -> &'static str {
        if cfg!(windows) {
            "excluded from clipboard history, cloud sync and clipboard monitors"
        } else {
            "marked as secret for clipboard managers"
        }
    }

    pub fn set(&mut self, text: &str) -> Result<(), String> {
        let cb = self.inner.as_mut().ok_or("clipboard unavailable")?;
        let mut last = String::new();
        // Another process may hold the clipboard open for a moment.
        for _ in 0..5 {
            match isolated(cb.set()).text(text) {
                Ok(()) => return Ok(()),
                Err(e) => last = e.to_string(),
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        Err(last)
    }

    /// Clears the clipboard only if it still holds `ours`, so text the
    /// operator copied since then is left alone.
    pub fn clear_if(&mut self, ours: &str) -> bool {
        let Some(cb) = self.inner.as_mut() else {
            return false;
        };
        let current = Zeroizing::new(cb.get_text().unwrap_or_default());
        if !crypto::ct_eq(current.as_bytes(), ours.as_bytes()) {
            return false;
        }
        let blank = cb.set_text(String::new()).is_ok();
        cb.clear().is_ok() || blank
    }
}

#[cfg(windows)]
fn isolated(set: arboard::Set<'_>) -> arboard::Set<'_> {
    use arboard::SetExtWindows;
    set.exclude_from_history().exclude_from_cloud().exclude_from_monitoring()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn isolated(set: arboard::Set<'_>) -> arboard::Set<'_> {
    use arboard::SetExtLinux;
    set.exclude_from_history()
}

#[cfg(target_os = "macos")]
fn isolated(set: arboard::Set<'_>) -> arboard::Set<'_> {
    use arboard::SetExtApple;
    set.exclude_from_history()
}
