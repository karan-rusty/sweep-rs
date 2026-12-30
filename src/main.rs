fn main() {
    let dir = std::env::args().nth(1).unwrap();
    for name in ["target", "node_modules"] {
        for p in glob::glob(&format!("{dir}/**/{name}")).unwrap() {
            println!("{}", p.unwrap().display());
        }
    }
}
