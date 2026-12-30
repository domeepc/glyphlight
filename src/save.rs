//! Writing and reading a game's saves. The bytes are the game's own.
//!
//! A slot is `SLOT.save`, the save before it `SLOT.bak`, and `SLOT.tmp` while writing. Every call holds a lock on the
//! file `lock` in the folder, so no reader sees the moment between the two renames of a write.

use std::{
    cmp::Reverse,
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Most bytes of the game in one save.
pub const MOST: usize = 64 << 20;
pub(crate) const LONGEST_SLOT: usize = 32;
const LONGEST_GAME: usize = 64;
const MAGIC: &[u8; 8] = b"GLYSAVE1";
/// Magic, checksum, version and the name with its length, before the game's bytes.
const LARGEST: usize = 8 + 8 + 4 + 1 + LONGEST_GAME + MOST;

/// Where one game keeps its saves.
#[derive(Clone, Debug)]
pub struct Saves {
    dir: PathBuf,
    game: String,
}

/// What a slot holds.
#[derive(Clone, PartialEq, Debug)]
pub struct Save {
    /// The version it was written with: convert older ones, refuse newer ones.
    pub version: u32,
    pub bytes: Vec<u8>,
    /// Set if this is the backup, one save older: why the newest could not be used.
    pub backup: Option<String>,
}

/// A slot that has been written.
#[derive(Clone, PartialEq, Debug)]
pub struct Slot {
    pub name: String,
    pub time: SystemTime,
}

impl Saves {
    /// In the folder the system has for this. Creates nothing yet.
    pub fn new(game: &str) -> Result<Saves, String> {
        let data = std::env::var_os(if cfg!(windows) { "APPDATA" } else { "XDG_DATA_HOME" });
        let home = data_home(data, std::env::home_dir()).ok_or("no home folder to keep saves in")?;
        Saves::at(home.join(game).join("saves"), game)
    }

    /// In a folder of the game's own.
    pub fn at(dir: impl Into<PathBuf>, game: &str) -> Result<Saves, String> {
        let allowed = |c: char| c.is_ascii_alphanumeric() || " -_".contains(c);
        if !named(game, LONGEST_GAME, allowed) || game.trim() != game {
            return Err(format!("not a name for a game: {game:?}"));
        }
        Ok(Saves { dir: dir.into(), game: game.into() })
    }

    /// Replaces what the slot holds, and keeps that as its backup. Waits for the disk.
    pub fn write(&self, slot: &str, version: u32, bytes: &[u8]) -> Result<(), String> {
        check_slot(slot)?;
        if bytes.len() > MOST {
            return Err(format!("a save of {} bytes is too large", bytes.len()));
        }
        let all = pack(&self.game, version, bytes);
        let [save, backup, beside] = ["save", "bak", "tmp"].map(|end| self.file(slot, end));
        let failed = |why: io::Error| format!("cannot write {}: {why}", save.display());
        fs::create_dir_all(&self.dir).map_err(failed)?;
        let _lock = self.lock();
        let written = (|| {
            let mut file = File::create(&beside)?;
            file.write_all(&all)?;
            file.sync_all()?; // before any rename, or a power cut can leave an empty file
            drop(file); // Windows
            // A damaged one must not replace the good backup.
            if self.load(&save).is_ok() {
                fs::rename(&save, &backup)?;
            }
            fs::rename(&beside, &save)
        })();
        if let Err(why) = written {
            let _ = fs::remove_file(&beside);
            return Err(failed(why));
        }
        // The save is in place, and some drives refuse this.
        #[cfg(unix)]
        let _ = File::open(&self.dir).and_then(|dir| dir.sync_all());
        Ok(())
    }

    /// The save in a slot, or its backup if that cannot be used. `Ok(None)`: never saved.
    pub fn read(&self, slot: &str) -> Result<Option<Save>, String> {
        check_slot(slot)?;
        let _lock = self.lock();
        let save = self.file(slot, "save");
        let why = match self.load(&save) {
            Ok(save) => return Ok(Some(save)),
            Err(why) => why,
        };
        let missing = |e: &io::Error| e.kind() == io::ErrorKind::NotFound;
        match self.load(&self.file(slot, "bak")) {
            Ok(older) => Ok(Some(Save { backup: Some(why.to_string()), ..older })),
            Err(too) if missing(&why) && missing(&too) => Ok(None),
            Err(too) => Err(format!("cannot read {}: {why}; its backup: {too}", save.display())),
        }
    }

    /// The slots written, newest first. A damaged one is listed too, and shows itself on `read`.
    pub fn list(&self) -> Result<Vec<Slot>, String> {
        let _lock = self.lock();
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(why) => return Err(format!("cannot list {}: {why}", self.dir.display())),
        };
        // Whether the time is the save's own, not the backup's.
        let mut found = BTreeMap::<String, (bool, SystemTime)>::new();
        for entry in entries.flatten() {
            let file = entry.file_name();
            let Some((name, end @ ("save" | "bak"))) = file.to_str().and_then(|f| f.rsplit_once('.')) else { continue };
            let Ok(about) = fs::metadata(entry.path()) else { continue };
            let Ok(time) = about.modified() else { continue };
            if about.is_file() && check_slot(name).is_ok() && (end == "save" || !found.contains_key(name)) {
                found.insert(name.into(), (end == "save", time));
            }
        }
        let mut slots: Vec<Slot> = found.into_iter().map(|(name, (_, time))| Slot { name, time }).collect();
        slots.sort_by_key(|slot| Reverse(slot.time));
        Ok(slots)
    }

    fn file(&self, slot: &str, end: &str) -> PathBuf {
        self.dir.join(format!("{slot}.{end}"))
    }

    /// Held until dropped. Without a folder, or on a drive without locks, the call runs unlocked.
    fn lock(&self) -> Option<File> {
        // Not `File::create` and not append only: on Windows the first may fail on a locked file, the second cannot lock.
        let file = File::options().write(true).create(true).truncate(false).open(self.dir.join("lock")).ok()?;
        let _ = file.lock();
        Some(file)
    }

    fn load(&self, path: &Path) -> io::Result<Save> {
        let mut all = Vec::new();
        File::open(path)?.take(LARGEST as u64 + 1).read_to_end(&mut all)?;
        parse(&self.game, &all).map_err(io::Error::other)
    }
}

/// Neither a slot nor a game can hold a dot or a separator, nor be a Windows device name.
fn named(name: &str, longest: usize, allowed: impl Fn(char) -> bool) -> bool {
    let lower = name.to_ascii_lowercase();
    let port = lower.strip_prefix("com").or_else(|| lower.strip_prefix("lpt"));
    let device = ["con", "prn", "aux", "nul"].contains(&lower.as_str())
        || port.is_some_and(|n| n.len() == 1 && n.as_bytes().iter().all(u8::is_ascii_digit));
    (1..=longest).contains(&name.len()) && name.chars().all(allowed) && !device
}

/// Lower case only: `A` and `a` are one file on Windows and macOS, two on Linux.
fn check_slot(slot: &str) -> Result<(), String> {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_".contains(c);
    if named(slot, LONGEST_SLOT, allowed) { Ok(()) } else { Err(format!("not a name for a slot: {slot:?}")) }
}

/// Where the system keeps programs' data. A relative path counts as missing: it would save wherever the game was
/// started from.
fn data_home(data: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    let home = home.filter(|p| p.is_absolute());
    if cfg!(target_os = "macos") {
        return home.map(|p| p.join("Library/Application Support"));
    }
    let under = if cfg!(windows) { "AppData/Roaming" } else { ".local/share" };
    data.map(PathBuf::from).filter(|p| p.is_absolute()).or_else(|| home.map(|p| p.join(under)))
}

/// FNV-1a: any one changed byte always changes it.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

/// The magic, the checksum of all that follows, the version, the game's name after its length, the game's bytes.
/// Little endian.
fn pack(game: &str, version: u32, bytes: &[u8]) -> Vec<u8> {
    let mut all = [&MAGIC[..], &[0; 8], &version.to_le_bytes(), &[game.len() as u8], game.as_bytes(), bytes].concat();
    let sum = checksum(&all[16..]);
    all[8..16].copy_from_slice(&sum.to_le_bytes());
    all
}

fn parse(game: &str, all: &[u8]) -> Result<Save, &'static str> {
    const CUT: &str = "damaged or cut off";
    if all.len() > LARGEST {
        return Err("too large");
    }
    let (_, rest) = all.split_first_chunk().filter(|(magic, _)| *magic == MAGIC).ok_or("not a save")?;
    let (sum, rest) = rest.split_first_chunk().ok_or(CUT)?;
    if u64::from_le_bytes(*sum) != checksum(rest) {
        return Err(CUT);
    }
    let (version, rest) = rest.split_first_chunk().ok_or(CUT)?;
    let (&len, rest) = rest.split_first().ok_or(CUT)?;
    let (name, bytes) = rest.split_at_checked(len.into()).ok_or(CUT)?;
    if name != game.as_bytes() {
        return Err("a save of another game");
    }
    Ok(Save { version: u32::from_le_bytes(*version), bytes: bytes.to_vec(), backup: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    /// A folder of the test's own, gone before and after it. Never `Saves::new`: that is the player's home.
    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> (Temp, Saves) {
            let dir = std::env::temp_dir().join(format!("glyphlight-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            let saves = Saves::at(&dir, "test").unwrap();
            (Temp(dir), saves)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn got(saves: &Saves) -> (u32, Vec<u8>, bool) {
        let save = saves.read("a").unwrap().unwrap();
        (save.version, save.bytes, save.backup.is_some())
    }

    #[test]
    fn a_damaged_save_gives_the_one_before() {
        let (dir, saves) = Temp::new("damaged");
        assert_eq!(saves.read("a"), Ok(None));
        saves.write("a", 1, b"one").unwrap();
        saves.write("a", 2, b"two").unwrap();
        assert_eq!(got(&saves), (2, b"two".to_vec(), false));
        let path = dir.0.join("a.save");
        let good = fs::read(&path).unwrap();
        let cut = (0..good.len()).map(|n| good[..n].to_vec());
        let flipped = (0..good.len()).map(|i| {
            let mut bad = good.clone();
            bad[i] ^= 1;
            bad
        });
        for bad in cut.chain(flipped) {
            fs::write(&path, bad).unwrap();
            assert_eq!(got(&saves), (1, b"one".to_vec(), true));
        }
        File::options().write(true).open(&path).unwrap().set_len(LARGEST as u64 + 1).unwrap();
        let older = saves.read("a").unwrap().unwrap();
        assert_eq!((older.version, older.backup.as_deref()), (1, Some("too large")));
        saves.write("a", 3, b"three").unwrap();
        assert_eq!(got(&saves), (3, b"three".to_vec(), false));
        fs::remove_file(&path).unwrap();
        assert_eq!(got(&saves), (1, b"one".to_vec(), true));
        fs::write(&path, "bad").unwrap();
        fs::write(dir.0.join("a.bak"), "bad").unwrap();
        assert!(saves.read("a").is_err());
    }

    #[test]
    fn a_write_that_stops_leaves_the_old_save() {
        let (dir, saves) = Temp::new("stops");
        saves.write("a", 1, b"one").unwrap();
        let beside = dir.0.join("a.tmp");
        fs::create_dir(&beside).unwrap();
        assert!(saves.write("a", 2, b"two").is_err());
        assert_eq!(got(&saves), (1, b"one".to_vec(), false));
        fs::remove_dir(&beside).unwrap();
        fs::write(&beside, "garbage").unwrap();
        saves.write("a", 2, b"two").unwrap();
        assert_eq!(got(&saves), (2, b"two".to_vec(), false));
        fs::rename(dir.0.join("a.save"), dir.0.join("a.bak")).unwrap();
        assert_eq!(got(&saves), (2, b"two".to_vec(), true));
    }

    #[test]
    fn save_names_and_sizes_are_checked() {
        let (dir, saves) = Temp::new("names");
        let long = "a".repeat(33);
        for slot in ["", "..", "a/b", "a\\b", "A", "nul", "com1", "é", &long] {
            assert!(saves.write(slot, 1, b"x").is_err() && saves.read(slot).is_err(), "{slot:?}");
        }
        assert!(Saves::at(&dir.0, "The Wood").is_ok());
        for game in ["Con", " x", &"a".repeat(65)] {
            assert!(Saves::at(&dir.0, game).is_err(), "{game:?}");
        }
        assert!(saves.write("a", 1, &vec![0; MOST + 1]).is_err() && !dir.0.exists());
        saves.write("a", 1, b"").unwrap();
        assert_eq!(got(&saves), (1, vec![], false));
        assert!(Saves::at(&dir.0, "other").unwrap().read("a").unwrap_err().contains("another game"));
    }

    #[test]
    fn saves_are_listed_newest_first() {
        let (dir, saves) = Temp::new("list");
        assert_eq!(saves.list(), Ok(vec![]));
        for slot in ["a", "b", "b", "c"] {
            saves.write(slot, 1, b"x").unwrap();
        }
        fs::remove_file(dir.0.join("b.save")).unwrap();
        for stray in ["x.tmp", "B.save", "notes.txt"] {
            fs::write(dir.0.join(stray), "x").unwrap();
        }
        let at = |seconds| UNIX_EPOCH + Duration::from_secs(seconds);
        for (file, seconds) in [("a.save", 10), ("b.bak", 20), ("c.save", 10)] {
            File::options().write(true).open(dir.0.join(file)).unwrap().set_modified(at(seconds)).unwrap();
        }
        let slot = |name: &str, seconds| Slot { name: name.into(), time: at(seconds) };
        assert_eq!(saves.list(), Ok(vec![slot("b", 20), slot("a", 10), slot("c", 10)]));
    }

    #[test]
    fn a_save_folder_is_absolute() {
        assert_eq!(data_home(None, None), None);
        assert_eq!(data_home(Some("data".into()), Some("home".into())), None);
        assert_eq!(data_home(Some("".into()), None), None);
        let home = std::env::temp_dir();
        assert!(data_home(Some("data".into()), Some(home.clone())).unwrap().starts_with(home));
    }

    #[test]
    fn threads_may_save_at_once() {
        let (_dir, saves) = Temp::new("threads");
        saves.write("a", 1, b"x").unwrap();
        std::thread::scope(|scope| {
            let writers: Vec<_> =
                (0..4).map(|_| scope.spawn(|| (0..10).for_each(|_| saves.write("a", 1, b"x").unwrap()))).collect();
            while !writers.iter().all(|writer| writer.is_finished()) {
                assert_eq!(got(&saves), (1, b"x".to_vec(), false));
            }
        });
    }
}
