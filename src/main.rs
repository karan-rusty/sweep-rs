use bytesize::ByteSize;
use clap::Parser;
use dialoguer::{Confirm, MultiSelect, console::Term};
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

mod age;
mod delete;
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
    let total = found.iter().map(|f| f.size).sum();
    let line = |f: &scan::Found| {
        let size = ByteSize(f.size);
        format!("{size:<10} {:>4}d {}", f.days, f.path.display())
    };
    let lines: Vec<String> = found.iter().map(line).collect();
    if found.is_empty() {
        println!("nothing to sweep");
        return;
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        let text = format!("{} total\n{}", ByteSize(total), lines.join("\n"));
        let _ = writeln!(std::io::stdout(), "{text}");
        return;
    }
    println!("{} total", ByteSize(total));
    let Ok(picked) = MultiSelect::new().items(&lines).interact_opt() else {
        return quit();
    };
    let Some(picked) = picked else { return };
    if picked.is_empty() {
        return;
    }
    let sum = picked.iter().map(|i| found[*i].size).sum();
    let s = if picked.len() == 1 { "" } else { "s" };
    let q = format!("delete {} folder{s}, {}?", picked.len(), ByteSize(sum));
    match Confirm::new().with_prompt(q).interact() {
        Ok(true) => {}
        Ok(false) => return,
        Err(_) => return quit(),
    }
    if args.dry_run {
        println!("dry run, nothing deleted");
        return;
    }
    let (freed, failed) = delete::delete_all(picked.iter().map(|i| &found[*i]));
    println!("freed {}", ByteSize(freed));
    if failed > 0 {
        std::process::exit(1);
    }
}
