use std::fs::File;
use std::path::PathBuf;
use super::*;

const OLD: Duration = Duration::from_secs(61 * 60);
const RECENT: Duration = Duration::from_secs(59 * 60);

fn cleaner() -> Cleaner {
    Cleaner::new(None, None).expect("Invalid default configuration")
}

fn new_file(path: PathBuf, now: SystemTime, age: Duration) -> PathBuf {
    File::create(&path).and_then(|file| file.set_modified(now - age)).expect("Unable to create the file");
    path
}

#[test]
fn deletes_only_old_module_files() {
    let now = SystemTime::now();
    let dir = std::env::temp_dir().join(format!("alfred-cleaner-{}", Uuid::new_v4()));
    let subdir = dir.join("subdir");
    fs::create_dir_all(&subdir).expect("Unable to create the directory");
    let module_file = |extension: &str| dir.join(format!("{}.{extension}", Uuid::new_v4()));

    let deleted = [
        new_file(module_file("wav"), now, OLD),
        new_file(module_file("mp3"), now, OLD),
    ];
    let kept = [
        new_file(module_file("wav"), now, RECENT),
        new_file(module_file("txt"), now, OLD),
        new_file(dir.join("holidays.wav"), now, OLD),
        new_file(subdir.join(format!("{}.wav", Uuid::new_v4())), now, OLD),
    ];
    let link = module_file("wav");
    std::os::unix::fs::symlink(&kept[2], &link).expect("Unable to create the link");
    let directory = module_file("wav");
    fs::create_dir(&directory).expect("Unable to create the directory");

    // at the second run everything is old, but the link and the directory are still ignored
    assert_eq!(cleaner().clean(&dir, now).expect("Unable to clean"), deleted.len());
    assert!(deleted.iter().all(|path| !path.exists()));
    assert!(kept.iter().all(|path| path.exists()));
    assert_eq!(cleaner().clean(&dir, now + OLD).expect("Unable to clean"), 1);
    assert!(!kept[0].exists());
    assert!(link.is_symlink() && directory.is_dir());

    fs::remove_dir_all(&dir).expect("Unable to delete the directory");
}

#[test]
fn recognizes_the_names_of_the_modules() {
    let cleaner = Cleaner::new(None, Some(" wav, OGG ,")).expect("Invalid configuration");
    let is_module_file = |name: &str| cleaner.is_module_file(Path::new(name));
    assert!(is_module_file("/tmp/f0b63f5a-4dc7-4956-afdd-3083ad789c47.wav"));
    assert!(is_module_file("/tmp/f0b63f5a-4dc7-4956-afdd-3083ad789c47.ogg"));
    assert!(!is_module_file("/tmp/f0b63f5a-4dc7-4956-afdd-3083ad789c47.mp3"));
    assert!(!is_module_file("/tmp/f0b63f5a-4dc7-4956-afdd-3083ad789c47"));
    assert!(!is_module_file("/tmp/f0b63f5a4dc74956afdd3083ad789c47.wav"));
    // uuid v1
    assert!(!is_module_file("/tmp/c232ab00-9414-11ec-b3c8-9f6bdeced846.wav"));
}

#[test]
fn rejects_an_invalid_age() {
    for value in ["", "0", "-1", "1h"] {
        assert!(Cleaner::new(Some(value), None).is_err(), "value {value}");
    }
}
