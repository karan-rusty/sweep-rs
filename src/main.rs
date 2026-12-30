use bytesize::ByteSize;
use dialoguer::{Confirm, MultiSelect};
use std::collections::HashSet;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::time::SystemTime;
use walkdir::WalkDir;
use walkdir::os::unix::MetadataExt;

struct Found {
    size: u64,
    days: u64,
    path: PathBuf,
}

fn size(p: &std::path::Path) -> (u64, SystemTime) {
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

fn newest_source(p: &std::path::Path) -> SystemTime {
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
                found.push(Found {
                    size: bytes,
                    days,
                    path: e.path().to_path_buf(),
                });
            }
            it.skip_current_dir();
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.size));
    let mut total = 0;
    let mut lines = vec![];
    for f in &found {
        lines.push(format!(
            "{:<10} {:>4}d {}",
            ByteSize(f.size),
            f.days,
            f.path.display()
        ));
        total += f.size;
    }
    if found.is_empty() {
        println!("nothing to sweep");
        return;
    }
    println!("{} total", ByteSize(total));
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        for l in &lines {
            println! {"{l}"};
        }
        return;
    }
    let picked = MultiSelect::new().items(&lines).interact_opt().unwrap();
    let Some(picked) = picked else { return };
    if picked.is_empty() {
        return;
    }
    let mut sum = 0;
    for i in &picked {
        sum += found[*i].size;
    }
    let q = format!("delete {} folders, {}?", picked.len(), ByteSize(sum));
    if !Confirm::new().with_prompt(q).interact().unwrap() {
        return;
    }
    let mut freed = 0;
    for i in picked {
        let f = &found[i];
        match std::fs::remove_dir_all(&f.path) {
            Ok(_) => {
                println!("deleted {}", f.path.display());
                freed += f.size;
            }
            Err(e) => println!("FAILED {}: {}", f.path.display(), e),
        }
    }
    println!("freed {}", ByteSize(freed));
}
