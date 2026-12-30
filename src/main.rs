use walkdir::WalkDir;

fn size(p: &std::path::Path) -> u64 {
    let mut total = 0;
    for e in WalkDir::new(p) {
        total += e.unwrap().metadata().unwrap().len();
    }
    total
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let mut it = WalkDir::new(dir).into_iter();
    while let Some(e) = it.next() {
        let e = match e {
            Ok(e) => e,
            Err(_) => continue,
        };
        if !e.file_type().is_dir() {
            continue;
        }
        if e.file_name() == "target" || e.file_name() == "node_modules" {
            println!("{} {}", size(e.path()), e.path().display());
            it.skip_current_dir();
        }
    }
}
