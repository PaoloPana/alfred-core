//! Deletes the old temporary files of the modules from `tmp_dir`.
//!
//! `tmp_dir` can be shared with other programs (it is `/tmp` by default), so only the files that follow the naming
//! convention of the modules are considered: `<uuid v4>.<extension>`, with one of the configured extensions.

use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, SystemTime};
use log::{debug, info, warn};
use uuid::Uuid;
use alfred_core::config::Config;

const MODULE_NAME: &str = "cleaner";
const DEFAULT_MAX_AGE_MINUTES: u64 = 60;
const DEFAULT_EXTENSIONS: &str = "wav,mp3";
const CHECK_INTERVAL: Duration = Duration::from_secs(5 * 60);

struct Cleaner {
    max_age: Duration,
    extensions: Vec<String>,
}

impl Cleaner {
    fn new(max_age_minutes: Option<&str>, extensions: Option<&str>) -> Result<Self, String> {
        let minutes = max_age_minutes.map_or(Ok(DEFAULT_MAX_AGE_MINUTES), |value| value.parse::<u64>()
            .ok()
            .filter(|minutes| *minutes > 0)
            .ok_or_else(|| format!("Invalid value for max_age_minutes: \"{value}\" (it must be a quoted positive integer)")))?;
        let extensions = extensions.unwrap_or(DEFAULT_EXTENSIONS)
            .split(',')
            .map(|extension| extension.trim().to_lowercase())
            .filter(|extension| !extension.is_empty())
            .collect();
        Ok(Self { max_age: Duration::from_secs(minutes.saturating_mul(60)), extensions })
    }

    /// Whether the name is `<uuid v4>.<extension>`, with the uuid in its usual form (lowercase, with hyphens).
    fn is_module_file(&self, path: &Path) -> bool {
        let stem = path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
        let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default().to_lowercase();
        self.extensions.contains(&extension)
            && Uuid::try_parse(stem).is_ok_and(|uuid| uuid.get_version_num() == 4 && uuid.to_string() == stem)
    }

    /// Deletes `path` if it is an old file of a module, returning whether it has been deleted.
    fn clean_file(&self, path: &Path, now: SystemTime) -> io::Result<bool> {
        if !self.is_module_file(path) {
            return Ok(false);
        }
        // symbolic links are not followed: they are not files
        let metadata = fs::symlink_metadata(path)?;
        // a file modified in the future is not old
        let age = now.duration_since(metadata.modified()?).unwrap_or_default();
        if !metadata.is_file() || age < self.max_age {
            return Ok(false);
        }
        fs::remove_file(path)?;
        debug!("Deleted {}", path.display());
        Ok(true)
    }

    /// Deletes the old files of `dir` (not of its subdirectories), returning how many have been deleted.
    fn clean(&self, dir: &Path, now: SystemTime) -> io::Result<usize> {
        let mut deleted = 0;
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            match self.clean_file(&path, now) {
                Ok(true) => deleted += 1,
                Ok(false) => {},
                Err(err) => warn!("Unable to clean {}: {err}", path.display()),
            }
        }
        Ok(deleted)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let config = Config::read(Some(MODULE_NAME));
    let cleaner = Cleaner::new(
        config.get_module_value("max_age_minutes").as_deref(),
        config.get_module_value("extensions").as_deref()
    )?;
    let dir = Path::new(&config.alfred.tmp_dir);
    info!("Cleaning {} from the files older than {} s ({})", dir.display(), cleaner.max_age.as_secs(), cleaner.extensions.join(", "));
    loop {
        match cleaner.clean(dir, SystemTime::now()) {
            Ok(0) => {},
            Ok(deleted) => info!("Deleted {deleted} files"),
            Err(err) => warn!("Unable to read {}: {err}", dir.display()),
        }
        sleep(CHECK_INTERVAL);
    }
}

#[cfg(test)]
#[path = "cleaner/tests.rs"]
mod tests;
