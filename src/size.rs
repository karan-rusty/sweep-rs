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
