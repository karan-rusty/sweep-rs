use crate::age::{newest_source, project};
use crate::size::size;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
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

fn measure(path: PathBuf, sources: &HashMap<PathBuf, SystemTime>) -> Found {
    let (size, t) = size(&path);
    let t = t.max(sources[project(&path)]);
    let days = t.elapsed().unwrap_or_default().as_secs() / 86400;
    Found { size, days, path }
}

pub fn scan(dir: &Path, min_days: u64) -> Vec<Found> {
    let mut paths = vec![];
    let mut it = WalkDir::new(dir).into_iter();
    while let Some(e) = it.next() {
        let Ok(e) = e else { continue };
        if !e.file_type().is_dir() || e.depth() == 0 {
            continue;
        }
        let name = e.file_name().to_string_lossy();
        if is_build_folder(e.path(), &name) {
            paths.push(e.path().to_path_buf());
            it.skip_current_dir();
        } else if name == "node_modules" || name.starts_with(".") {
            it.skip_current_dir();
        }
    }
    let projects: HashSet<PathBuf> = paths.iter().map(|p| project(p).to_path_buf()).collect();
    let sources = projects
        .into_par_iter()
        .map(|p| (p.clone(), newest_source(&p)))
        .collect();
    let mut found: Vec<Found> = paths
        .into_par_iter()
        .map(|p| measure(p, &sources))
        .collect();
    found.retain(|f| f.days >= min_days);
    found.sort_by_key(|f| std::cmp::Reverse(f.size));
    found
}
