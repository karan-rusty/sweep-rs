use std::fs;

fn look(dir: &str) {
    for e in fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if p.is_dir() {
            if e.file_name() == "target" || e.file_name() == "node_modules" {
                println!("{}", p.display());
            }
            look(p.to_str().unwrap());
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    look(&dir);
}
