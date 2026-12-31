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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn hard_links_count_once() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(tmp.path().join("a"), vec![1; 100_000]).unwrap();
        let before = size(tmp.path()).0;
        fs::hard_link(tmp.path().join("a"), tmp.path().join("b")).unwrap();
        assert!(before >= 100_000);
        assert_eq!(size(tmp.path()).0, before);
    }
}
