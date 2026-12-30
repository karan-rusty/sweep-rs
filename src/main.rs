use bytesize::ByteSize;
use std::collections::HashSet;
use walkdir::WalkDir;
use walkdir::os::unix::MetadataExt;

fn size(p: &std::path::Path) -> u64 {
    let mut total = 0;
    let mut seen = HashSet::new();
    for e in WalkDir::new(p) {
        let m = e.unwrap().metadata().unwrap();
        if seen.insert(m.ino()) {
            total += m.blocks() * 512;
        }
    }
    total
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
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
        if e.file_name().to_str().unwrap().starts_with(".") {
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
        if rust || node {
            found.push((size(e.path()), e.path().display().to_string()));
            it.skip_current_dir();
        }
    }
    found.sort();
    found.reverse();
    let mut total = 0;
    for f in &found {
        println!("{:<10} {}", ByteSize(f.0), f.1);
        total += f.0;
    }
    println!("{} total", ByteSize(total));
}
