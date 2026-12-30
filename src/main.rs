use bytesize::ByteSize;
use std::collections::HashSet;
use std::time::SystemTime;
use walkdir::WalkDir;
use walkdir::os::unix::MetadataExt;

fn size(p: &std::path::Path) -> (u64, SystemTime) {
    let mut total = 0;
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut seen = HashSet::new();
    for e in WalkDir::new(p) {
        let m = e.unwrap().metadata().unwrap();
        if seen.insert(m.ino()) {
            total += m.blocks() * 512;
        }
        newest = newest.max(m.modified().unwrap());
    }
    (total, newest)
}

fn newest_source(p: &std::path::Path) -> SystemTime {
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut it = WalkDir::new(p).into_iter();
    while let Some(e) = it.next() {
        let e = e.unwrap();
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

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let min_days: u64 = std::env::args()
        .nth(2)
        .unwrap_or("0".to_string())
        .parse()
        .unwrap();
    let mut found = vec![];
    let mut it = WalkDir::new(dir).into_iter();
    while let Some(e) = it.next() {
        let e = match e {
            Ok(e) => e,
            Err(_) => continue,
        };
        if !e.file_type().is_dir() || e.depth() == 0 {
            continue;
        }
        let venv = e.file_name() == ".venv" && e.path().join("pyvenu.cfg").exists();
        if !venv && e.file_name().to_string_lossy().starts_with(".") {
            it.skip_current_dir();
            continue;
        }
        let parent = e.path().parent().unwrap();
        let rust = e.file_name() == "target" && parent.join("cargo.toml").exists();
        let node = e.file_name() == "node_modules" && parent.join("package.json").exists();
        if e.file_name() == "node_modules" && !node {
            it.skip_current_dir();
            continue;
        }
        if rust || node || venv {
            let (bytes, t) = size(e.path());
            let repo = parent.ancestors().find(|p| p.join(".git").exists());
            let t = t.max(newest_source(repo.unwrap_or(parent)));
            let days = t.elapsed().unwrap_or_default().as_secs() / 86400;
            if days >= min_days {
                found.push((bytes, days, e.path().display().to_string()));
            }
            it.skip_current_dir();
        }
    }
    found.sort();
    found.reverse();
    let mut total = 0;
    for f in &found {
        println!("{:<10} {:>4}d {}", ByteSize(f.0), f.1, f.2);
        total += f.0;
    }
    println!("{} total", ByteSize(total));
}
