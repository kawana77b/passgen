//! System clipboard access.

#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(not(windows), path = "command.rs")]
mod platform;

use std::error::Error;

/// Copies `text` to the system clipboard.
///
/// Returns an error if the clipboard is unavailable.
pub fn write(text: &str) -> Result<(), Box<dyn Error>> {
    platform::write(text)
}
