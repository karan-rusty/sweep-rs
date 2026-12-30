use std::path::{Path, PathBuf};

pub struct Found {
    pub size: u64,
    pub days: u64,
    pub path: PathBuf,
}

pub fn is_build_folder(p: &Path, name: &str) -> bool {
    match name {
        "target" => p.with_file_name("Cargo.toml").exists(),
        "node_modules" => p.with_file_name("package.json").exists(),
        ".venv" => p.join("pyvenv.cfg").exists(),
        _ => false,
    }
}
