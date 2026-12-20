//! Clipboard access through the Win32 API.

use std::error::Error;

/// Copies `text` to the clipboard as Unicode text.
pub fn write(text: &str) -> Result<(), Box<dyn Error>> {
    clipboard_win::set_clipboard_string(text).map_err(|e| e.to_string().into())
}
