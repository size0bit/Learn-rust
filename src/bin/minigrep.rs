use learn_rust::minigrep_project::{MinigrepError, parse_search_config, search_file};

const HELP_TEXT: &str = "\
Usage:
  cargo run --bin minigrep -- <query> <file-or-dir> [--ignore-case] [--whole-word] [--recursive] [--ext rs,md] [--ignore-dir target,.git]

Options:
  --ignore-case   Match without case sensitivity
  --whole-word    Match whole words only
  --recursive     Search directories recursively
  --ext <list>    Restrict search to file extensions, e.g. rs,md
  --ignore-dir    Skip directory names during recursive search
  --help, -h      Show this help message
";

fn main() {
    match run() {
        Ok(exit_code) => std::process::exit(exit_code),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}

fn run() -> Result<i32, MinigrepError> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h") {
        print!("{HELP_TEXT}");
        return Ok(0);
    }

    let borrowed_args: Vec<&str> = args.iter().map(String::as_str).collect();
    let config = parse_search_config(&borrowed_args)?;
    let matches = search_file(&config)?;

    if matches.is_empty() {
        println!("no matches");
        return Ok(1);
    }

    let show_path = matches.len() > 1
        || matches
            .first()
            .map(|hit| hit.path.as_path().is_file())
            .unwrap_or(false);

    for hit in matches {
        if show_path {
            println!("{}:{}:{}", hit.path.display(), hit.line_number, hit.line);
        } else {
            println!("{}:{}", hit.line_number, hit.line);
        }
    }

    Ok(0)
}
