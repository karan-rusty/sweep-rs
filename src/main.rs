use bytesize::ByteSize;
use clap::Parser;
use dialoguer::{Confirm, MultiSelect, console::Term};
use std::io::IsTerminal;
use std::path::PathBuf;

mod age;
mod scan;
mod size;

#[derive(Parser)]
struct Args {
    #[arg(default_value = ".")]
    dir: PathBuf,
    #[arg(long, value_name = "DAYS", default_value_t = 0)]
    older_than: u64,
    #[arg(long)]
    dry_run: bool,
}

fn quit() {
    let _ = Term::stderr().show_cursor();
    std::process::exit(130);
}

fn main() {
    let args = Args::parse();
    ctrlc::set_handler(quit).unwrap();
    let dir = match args
        .dir
        .canonicalize()
        .and_then(|d| std::fs::read_dir(&d).map(|_| d))
    {
        Ok(d) => d,
        Err(e) => {
            println!("sweep: {}: {e}", args.dir.display());
            std::process::exit(1);
        }
    };
    let found = scan::scan(&dir, args.older_than);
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
    let Ok(picked) = MultiSelect::new().items(&lines).interact_opt() else {
        return quit();
    };
    let Some(picked) = picked else { return };
    if picked.is_empty() {
        return;
    }
    let mut sum = 0;
    for i in &picked {
        sum += found[*i].size;
    }
    let q = format!("delete {} folders, {}?", picked.len(), ByteSize(sum));
    match Confirm::new().with_prompt(q).interact() {
        Ok(true) => {}
        Ok(false) => return,
        Err(_) => return quit(),
    }
    if args.dry_run {
        println!("dry run, nothing deleted");
        return;
    }
    let mut freed = 0;
    let mut failed = false;
    for f in picked.iter().map(|i| &found[*i]) {
        if let Err(e) = std::fs::remove_dir_all(&f.path) {
            eprintln!("sweep: {}: {e}", f.path.display());
            failed = true;
            continue;
        }
        println!("deleted {}", f.path.display());
        freed += f.size;
    }
    println!("freed {}", ByteSize(freed));
    if failed {
        std::process::exit(1);
    }
}
