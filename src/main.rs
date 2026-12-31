use bytesize::ByteSize;
use dialoguer::{Confirm, MultiSelect};
use std::io::IsTerminal;

mod age;
mod scan;
mod size;
use scan::Found;

fn delete(f: &Found) -> u64 {
    match std::fs::remove_dir_all(&f.path) {
        Ok(_) => {
            println!("deleted {}", f.path.display());
            f.size
        }
        Err(e) => {
            println!("FAILED {}: {}", f.path.display(), e);
            0
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let min_days: u64 = std::env::args()
        .nth(2)
        .unwrap_or("0".to_string())
        .parse()
        .unwrap();
    let found = scan::scan(&dir, min_days);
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
        freed += delete(&found[i]);
    }
    println!("freed {}", ByteSize(freed));
}
