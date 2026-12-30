use std::collections::HashSet;
use std::path::Path;
use std::time::SystemTime;
use walkdir::WalkDir;
use walkdir::os::unix::MetadataExt;

pub fn size(p: &Path) -> (u64, SystemTime) {
    let mut total = 0;
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut seen = HashSet::new();
    for e in WalkDir::new(p).into_iter().flatten() {
        let Ok(m) = e.metadata() else { continue };
        if seen.insert(m.ino()) {
            total += m.blocks() * 512;
        }
        newest = newest.max(m.modified().unwrap());
    }
    (total, newest)
}

pub fn newest_source(p: &std::path::Path) -> SystemTime {
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut it = WalkDir::new(p).into_iter();
    while let Some(e) = it.next() {
        let Ok(e) = e else { continue };
        let name = e.file_name().to_string_lossy();
        if e.depth() > 0 && (name.starts_with(".") || name == "target" || name == "node_modules") {
            if e.file_type().is_dir() {
                it.skip_current_dir();
            }
            continue;
        }
        if e.file_type().is_file() {
            newest = newest.max(e.metadata().unwrap().modified().unwrap());
        }
    }
    newest
}
