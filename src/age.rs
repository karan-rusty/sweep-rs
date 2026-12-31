use std::path::Path;
use std::time::SystemTime;
use walkdir::WalkDir;

pub fn project(path: &Path) -> &Path {
    let parent = path.parent().unwrap();
    let repo = parent.ancestors().find(|p| p.join(".git").exists());
    repo.unwrap_or(parent)
}

pub fn newest_source(p: &std::path::Path) -> SystemTime {
    let mut newest = SystemTime::UNIX_EPOCH;
    let depth = if p.join(".git").exists() {
        usize::MAX
    } else {
        3
    };
    let mut it = WalkDir::new(p).max_depth(depth).into_iter();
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
            if let Ok(t) = e.metadata().map(|m| m.modified().unwrap()) {
                newest = newest.max(t);
            }
        }
    }
    newest
}
