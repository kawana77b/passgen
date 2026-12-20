//! Clipboard access through external commands (macOS, Linux and other Unix systems).

use std::error::Error;
use std::io::{self, ErrorKind, Write};
use std::process::{Command, ExitStatus, Stdio};

/// Copies `text` to the clipboard by piping it to the first installed clipboard command.
///
/// Returns an error if no command is installed, or if the command fails.
pub fn write(text: &str) -> Result<(), Box<dyn Error>> {
    for command in commands() {
        match pipe_to(command, text) {
            // Not installed: try the next one.
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => return Err(format!("{}: {status}", command[0]).into()),
        }
    }
    Err("no clipboard utilities available, please install wl-clipboard, xclip or xsel".into())
}

/// Clipboard commands in order of preference.
#[cfg(target_os = "macos")]
fn commands() -> Vec<&'static [&'static str]> {
    vec![&["pbcopy"]]
}

/// Clipboard commands in order of preference.
#[cfg(not(target_os = "macos"))]
fn commands() -> Vec<&'static [&'static str]> {
    let mut commands: Vec<&'static [&'static str]> = Vec::new();
    if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
        commands.push(&["wl-copy"]);
    }
    commands.push(&["xclip", "-in", "-selection", "clipboard"]);
    commands.push(&["xsel", "--input", "--clipboard"]);
    commands.push(&["termux-clipboard-set"]);
    commands.push(&["clip.exe"]); // WSL
    commands
}

fn pipe_to(command: &[&str], text: &str) -> io::Result<ExitStatus> {
    let mut child = Command::new(command[0])
        .args(&command[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Taking stdin closes it after the write, which signals EOF to the command.
    let written = child.stdin.take().unwrap().write_all(text.as_bytes());
    let status = child.wait()?;
    written?;
    Ok(status)
}
