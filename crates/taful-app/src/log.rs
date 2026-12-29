//! The error log: what went wrong, kept where the user can find it. The
//! Windows release has no console, so without it a failure leaves no trace.
//!
//! [`crate::log_error!`] prints to stderr and, once [`init`] has run, adds a
//! line to `<data dir>/logs/taful.log`. At [`MAX_BYTES`] the file becomes
//! `taful.old.log` (replacing the one before), so the folder never holds
//! more than twice that.
//!
//! Entries are error messages, ids and paths. Never log a hand, an answer or
//! anything the user typed.

use std::fmt::Arguments;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The size at which the log starts over.
pub const MAX_BYTES: u64 = 512 * 1024;
/// The longest entry; the rest of a message is cut.
const MAX_ENTRY: usize = 2_000;

const FILE: &str = "taful.log";
const OLD_FILE: &str = "taful.old.log";

static DIR: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The log's folder for a data folder.
pub fn dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

/// Starts writing to `data_dir`'s log, panics included.
pub fn init(data_dir: &Path) {
    *DIR.lock().unwrap_or_else(|e| e.into_inner()) = Some(dir(data_dir));
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("panic");
        let at = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()));
        record(format_args!(
            "panic at {}: {}",
            at.as_deref().unwrap_or("?"),
            without_values(message)
        ));
        default(info);
    }));
}

/// A panic message up to its first quoted value: a string or a debug-printed
/// value there may be the user's text.
fn without_values(message: &str) -> &str {
    let end = message.find(['`', '"']).unwrap_or(message.len());
    message[..end].trim_end()
}

/// Prints an entry to stderr and adds it to the log. Use
/// [`crate::log_error!`].
pub fn write(message: Arguments<'_>) {
    // `eprintln!` panics when stderr is closed; the log must not.
    let _ = writeln!(std::io::stderr(), "taful: {message}");
    record(message);
}

/// Adds an entry to the log only.
pub fn record(message: Arguments<'_>) {
    let dir = DIR.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = dir.as_deref() {
        // A log that cannot be written has nowhere to report it.
        let _ = append(dir, &entry(&message.to_string()), MAX_BYTES);
    }
}

/// One line: the local time and the message, without line breaks.
fn entry(message: &str) -> String {
    let now = jiff::Zoned::now().strftime("%Y-%m-%d %H:%M:%S");
    let message: String = message
        .chars()
        .take(MAX_ENTRY)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!("{now} {message}\n")
}

fn append(dir: &Path, line: &str, max: u64) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(FILE);
    let size = std::fs::metadata(&path).map_or(0, |m| m.len());
    if size > 0 && size + line.len() as u64 > max {
        // Replaces the older file. If it cannot (someone has it open), the
        // log starts over in place rather than grow.
        if std::fs::rename(&path, dir.join(OLD_FILE)).is_err() {
            std::fs::write(&path, "")?;
        }
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?
        .write_all(line.as_bytes())
}

/// Logs a failure: `log_error!("saving the theme failed: {e}")`.
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::log::write(::std::format_args!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_log_starts_over_at_its_limit() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = dir(tmp.path());
        for i in 0..100 {
            append(&dir, &format!("line {i:04}\n"), 100).unwrap();
        }
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        let (new, old) = (read(FILE), read(OLD_FILE));
        assert!(new.len() <= 100 && old.len() <= 100);
        assert!(new.ends_with("line 0099\n"), "{new}");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    }

    #[test]
    fn an_entry_is_one_short_line() {
        let e = entry(&format!("a\nb\r\n{}", "x".repeat(10_000)));
        assert_eq!(e.matches('\n').count(), 1);
        assert!(e.ends_with('\n') && e.len() < MAX_ENTRY + 50);
        assert!(e.contains(" a b"));
    }

    #[test]
    fn panic_messages_lose_quoted_values() {
        assert_eq!(
            without_values("byte index 1 is not a char boundary; it is inside 'é' of `é secret`"),
            "byte index 1 is not a char boundary; it is inside 'é' of"
        );
        assert_eq!(
            without_values("called `Result::unwrap()` on an `Err` value: \"x\""),
            "called"
        );
        assert_eq!(without_values("index out of bounds"), "index out of bounds");
    }
}
