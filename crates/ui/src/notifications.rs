use std::process::Command;
use std::thread;

/// Sends a native macOS desktop notification via `osascript` without blocking the UI thread.
pub fn send_notification_async(title: String, body: String) {
    thread::spawn(move || {
        let _ = send_notification_sync(&title, &body);
    });
}

/// Sends a native macOS notification and returns an error string if invocation fails.
pub fn send_notification_sync(title: &str, body: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let script = format!(
            "display notification \"{}\" with title \"{}\"",
            escape_applescript(body),
            escape_applescript(title)
        );
        let output = Command::new("osascript")
            .args(["-e", &script])
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, body);
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn escape_applescript(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "macos")]
    #[test]
    fn escapes_applescript_quotes_and_slashes() {
        assert_eq!(
            super::escape_applescript("DS4 \"Pro\" \\ 100%\nOK"),
            "DS4 \\\"Pro\\\" \\\\ 100% OK"
        );
    }
}
