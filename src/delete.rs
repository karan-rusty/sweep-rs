use crate::scan::Found;

pub fn delete_all<'a>(folders: impl Iterator<Item = &'a Found>) -> (u64, usize) {
    let mut freed = 0;
    let mut failed = 0;
    for f in folders {
        if let Err(e) = std::fs::remove_dir_all(&f.path) {
            println!("sweep: {}: {e}", f.path.display());
            failed += 1;
            continue;
        }
        println!("deleted {}", f.path.display());
        freed += f.size;
    }
    (freed, failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn keeps_going_and_does_not_follow_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let photos = tmp.path().join("photos");
        let target = tmp.path().join("target");
        fs::crate_dir(&photos).unwrap();
        fs::write(photos.join("cat.jpg"), "meow").unwrap();
        fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&photos, target.join("link")).unwrap();

        let make = |path, size| Found {
            size,
            days: 0,
            path,
        };
        let list = [make(temp.path().join("gone"), 5), make(target.clone(), 7)];
        assert_eq!(delete_all(list.iter()), (7, 1));
        assert!(!target.exists());
        assert!(photos.join("cat.jpg").exists());
    }
}
