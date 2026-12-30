//! Files that are read again when they change on disk, for trying an asset without a restart.

use std::collections::VecDeque;
use std::fmt::Display;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

const PERIOD: Duration = Duration::from_millis(250);
const MOST_BYTES: u64 = 1 << 26;

/// Modification time and length.
type Stamp = (Option<SystemTime>, u64);

struct Watched {
    path: PathBuf,
    /// What was last reported, and what the last look found.
    told: Option<Stamp>,
    seen: Option<Stamp>,
}

/// Looks at a set of files every quarter of a second, on the thread that asks. A change is reported once the file has
/// looked the same twice, so that it is no longer being written. A missing file is not reported until it is back.
///
/// shortcut: a second save of the same length within the file system's time step (2 s on FAT) is missed; compare
/// contents if that matters.
#[derive(Default)]
pub struct Watch {
    files: Vec<Watched>,
    changed: VecDeque<usize>,
    looked: Option<Instant>,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let about = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    Some((about.modified().ok(), about.len()))
}

impl Watch {
    /// Gives the file's number, counted from 0. The file need not exist yet. Call this **before** first reading the
    /// file, or a change between the two is missed.
    pub fn add(&mut self, path: impl Into<PathBuf>) -> usize {
        let path = path.into();
        let now = stamp(&path);
        self.files.push(Watched { path, told: now, seen: now });
        self.files.len() - 1
    }

    /// The number of a file that has changed and is no longer being written. Call until None, each frame.
    pub fn next_changed(&mut self) -> Option<usize> {
        if self.changed.is_empty() && self.looked.is_none_or(|at| at.elapsed() >= PERIOD) {
            self.look();
            self.looked = Some(Instant::now());
        }
        self.changed.pop_front()
    }

    fn look(&mut self) {
        for (i, file) in self.files.iter_mut().enumerate() {
            let now = stamp(&file.path);
            if now.is_some() && now == file.seen && now != file.told {
                file.told = now;
                self.changed.push_back(i);
            }
            file.seen = now;
        }
    }
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    // Asked before opening, as opening a FIFO would hang.
    if !std::fs::metadata(path).map_err(|e| e.to_string())?.is_file() {
        return Err("not a file".into());
    }
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    file.take(MOST_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MOST_BYTES {
        return Err("too large".into());
    }
    Ok(bytes)
}

/// Loads the file into `old`. On failure `old` stays, stderr says why, and it gives false. Files over 64 MiB are
/// refused.
///
/// What was made for the old value may not fit the new one: after a true, make kept poses of a rig anew with
/// `Rig::rest`, look bones and clips up again and plant coats anew.
pub fn replace<T, E: Display>(path: impl AsRef<Path>, old: &mut T, load: impl FnOnce(&[u8]) -> Result<T, E>) -> bool {
    let path = path.as_ref();
    match read(path).and_then(|bytes| load(&bytes).map_err(|e| e.to_string())) {
        Ok(new) => {
            *old = new;
            true
        }
        Err(why) => {
            eprintln!("glyphlight: {} was not reloaded: {why}", path.display());
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::Rig;
    use std::fs;

    fn scratch(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("glyphlight-{}-{name}", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    #[test]
    fn a_changed_file_is_told_once_when_it_is_written() {
        let (path, other) = (scratch("watched"), scratch("other"));
        fs::write(&path, "a").unwrap();
        let mut watch = Watch::default();
        assert_eq!(watch.add(&path), 0);
        // Looks, and what they reported: no sleeping, and lengths differ so that the clock's grain does not matter.
        let looks = |watch: &mut Watch, n: usize| {
            (0..n).for_each(|_| watch.look());
            watch.changed.drain(..).count()
        };
        assert_eq!(looks(&mut watch, 2), 0, "unchanged");
        fs::write(&path, "ab").unwrap();
        assert_eq!(looks(&mut watch, 1), 0);
        fs::write(&path, "abc").unwrap();
        assert_eq!(looks(&mut watch, 1), 0, "still being written");
        assert_eq!(looks(&mut watch, 1), 1);
        assert_eq!(looks(&mut watch, 1), 0);

        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
        drop(file);
        assert_eq!(looks(&mut watch, 2), 1, "an older one of the same length");

        fs::remove_file(&path).unwrap();
        assert_eq!(looks(&mut watch, 2), 0, "gone");
        fs::write(&other, "abcd").unwrap();
        fs::rename(&other, &path).unwrap();
        assert_eq!(looks(&mut watch, 2), 1, "renamed into place");

        fs::write(&path, "abcde").unwrap();
        let start = Instant::now();
        while watch.next_changed().is_none() {
            assert!(start.elapsed() < Duration::from_secs(10), "never told");
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(watch.next_changed(), None);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_bad_file_leaves_the_old_rig() {
        let figure = include_bytes!("../tests/figure.glb");
        let (good, cut, missing) = (scratch("good.glb"), scratch("cut.glb"), scratch("missing.glb"));
        fs::write(&good, figure).unwrap();
        fs::write(&cut, &figure[..figure.len() / 2]).unwrap();
        let mut rig = Rig::default();
        assert!(replace(&good, &mut rig, Rig::load));
        let bones = rig.bone_count();
        assert!(bones > 0);
        for bad in [&cut, &missing, &std::env::temp_dir()] {
            assert!(!replace(bad, &mut rig, Rig::load), "{}", bad.display());
            assert_eq!(rig.bone_count(), bones);
        }
        fs::remove_file(&good).unwrap();
        fs::remove_file(&cut).unwrap();
    }
}
