//! One Taful per data folder. The first one holds a lock on
//! `<data dir>/taful.lock` for as long as its process lives (the system lets
//! go of it even after a crash). A second one leaves a request file, which
//! the first answers by deleting it and coming to the front, and exits.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const LOCK_FILE: &str = "taful.lock";
const REQUEST_FILE: &str = "taful.show";
/// How often the running app looks for a request.
pub const POLL: Duration = Duration::from_millis(250);
/// How long a second start waits for an answer: a first one that is still
/// starting, or closing with a backup, takes a moment.
pub const PATIENCE: Duration = Duration::from_secs(15);

/// The lock, held until the process ends.
static HELD: OnceLock<File> = OnceLock::new();

/// What a start finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// No other Taful has this data open.
    First,
    /// The running one came to the front: exit.
    Shown,
    /// Another one has the data and does not answer.
    NoAnswer,
}

/// Takes the lock, or asks the Taful that has it to show its window.
pub fn start(data_dir: &Path, patience: Duration) -> Start {
    if HELD.get().is_some() {
        return Start::First;
    }
    match claim(data_dir, patience) {
        Ok((start, lock)) => {
            if let Some(lock) = lock {
                let _ = HELD.set(lock);
            }
            start
        }
        // A folder that cannot be written, or a disk without locks: opening
        // the database tells the user what is wrong, if anything is.
        Err(e) => {
            taful_app::log_error!("the guard against opening twice is off: {e}");
            Start::First
        }
    }
}

fn claim(data_dir: &Path, patience: Duration) -> std::io::Result<(Start, Option<File>)> {
    std::fs::create_dir_all(data_dir)?;
    let request = request_path(data_dir);
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data_dir.join(LOCK_FILE))?;
    let deadline = Instant::now() + patience;
    let mut asked = false;
    loop {
        match lock.try_lock() {
            Ok(()) => {
                // A request nobody answered (or this one's own, when the
                // first Taful was closing).
                let _ = std::fs::remove_file(&request);
                return Ok((Start::First, Some(lock)));
            }
            Err(TryLockError::Error(e)) => return Err(e),
            Err(TryLockError::WouldBlock) => {}
        }
        if !asked {
            // Another Taful is running: whatever goes wrong here, this one
            // must not open the same data. Tried again until the deadline.
            asked = std::fs::write(&request, "").is_ok();
        } else if !request.exists() {
            return Ok((Start::Shown, None));
        }
        if Instant::now() >= deadline {
            // The request stays: another start may be waiting on it, and
            // deleting it reads as an answer.
            return Ok((Start::NoAnswer, None));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn request_path(data_dir: &Path) -> PathBuf {
    data_dir.join(REQUEST_FILE)
}

/// Whether this process has the lock, and so answers requests.
pub fn is_first() -> bool {
    HELD.get().is_some()
}

/// Whether another start asked for the window since the last call. Only for
/// a process that has a window to show: taking a request answers it.
pub fn take_request(data_dir: &Path) -> bool {
    std::fs::remove_file(request_path(data_dir)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: Duration = Duration::from_millis(200);

    #[test]
    fn a_second_start_asks_the_first() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("new");
        let (start, lock) = claim(&dir, SHORT).unwrap();
        assert_eq!(start, Start::First);
        assert!(!take_request(&dir));

        // Nobody answers.
        assert_eq!(claim(&dir, SHORT).unwrap().0, Start::NoAnswer);
        assert!(take_request(&dir), "its request waits for the first one");

        // The first one answers.
        let d = dir.clone();
        let second = std::thread::spawn(move || claim(&d, Duration::from_secs(20)).unwrap().0);
        while !take_request(&dir) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(second.join().unwrap(), Start::Shown);

        // The first one closes: the next start is the first again.
        drop(lock);
        assert_eq!(claim(&dir, SHORT).unwrap().0, Start::First);
    }

    #[test]
    fn a_start_while_the_first_closes_takes_over() {
        let tmp = tempfile::tempdir().unwrap();
        let (_, lock) = claim(tmp.path(), SHORT).unwrap();
        let d = tmp.path().to_owned();
        let second = std::thread::spawn(move || claim(&d, Duration::from_secs(20)).unwrap().0);
        std::thread::sleep(SHORT);
        drop(lock);
        assert_eq!(second.join().unwrap(), Start::First);
        assert!(!take_request(tmp.path()), "no request is left behind");
    }
}
