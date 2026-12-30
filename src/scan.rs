use crate::utils::{newest_source, size};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use walkdir::WalkDir;

pub struct Found {
    pub size: u64,
    pub days: u64,
    pub path: PathBuf,
}

fn is_build_folder(p: &Path, name: &str) -> bool {
    match name {
        "target" => p.with_file_name("Cargo.toml").exists(),
        "node_modules" => p.with_file_name("package.json").exists(),
        ".venv" => p.join("pyvenv.cfg").exists(),
        _ => false,
    }
}

pub fn scan(dir: &str, min_days: u64) -> Vec<Found> {
    let start = Instant::now();
    let mut t_size = Duration::ZERO;
    let mut t_src = Duration::ZERO;
    let mut found = vec![];
    let mut it = WalkDir::new(dir).into_iter();
    while let Some(e) = it.next() {
        let Ok(e) = e else { continue };
        if !e.file_type().is_dir() || e.depth() == 0 {
            continue;
        }
        let name = e.file_name().to_string_lossy();
        if is_build_folder(e.path(), &name) {
            let parent = e.path().parent().unwrap();
            let t0 = Instant::now();
            let (bytes, t) = size(e.path());
            t_size += t0.elapsed();
            let repo = parent.ancestors().find(|p| p.join(".git").exists());
            let t0 = Instant::now();
            let t = t.max(newest_source(repo.unwrap_or(parent)));
            t_src += t0.elapsed();
            let days = t.elapsed().unwrap_or_default().as_secs() / 86400;
            if days >= min_days {
                found.push(Found {
                    size: bytes,
                    days,
                    path: e.path().to_path_buf(),
                });
            }
            it.skip_current_dir();
        } else if name == "node_modules" || name.starts_with(".") {
            it.skip_current_dir();
        }
    }
    println!("all {:?} size {t_size:?} source {t_src:?}", start.elapsed());
    found.sort_by_key(|f| std::cmp::Reverse(f.size));
    found
}
