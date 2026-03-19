use learn_rust::todo_cli_capstone::{
    TodoError, load_app_from_path, run_script_with_app, save_app_to_path,
};
use std::path::PathBuf;

const HELP_TEXT: &str = "\
Usage:
  cargo run --bin todo -- [--file path] \"add learn rust\" \"list\"

Options:
  --file <path>   Use a custom persistence file
  --help, -h      Show this help message

Examples:
  cargo run --bin todo -- \"add learn rust\" \"add write tests\" \"list\"
  cargo run --bin todo -- --file my-todos.txt \"complete 1\" \"list\"
  cargo run --bin todo -- --file my-todos.txt \"edit 1 learn more rust\" \"list pending\"
  cargo run --bin todo -- \"clear-completed\" \"list\"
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

fn run() -> Result<i32, TodoError> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        print!("{HELP_TEXT}");
        return Ok(0);
    }

    if args.is_empty() {
        return Err(TodoError::Usage(
            "usage: cargo run --bin todo -- [--file path] \"add learn rust\" \"list\"",
        ));
    }

    let (file_path, commands) = parse_todo_args(&args)?;
    let mut app = load_app_from_path(&file_path)?;
    let borrowed_commands: Vec<&str> = commands.iter().map(String::as_str).collect();
    let outputs = run_script_with_app(&mut app, &borrowed_commands)?;
    save_app_to_path(&app, &file_path)?;

    for output in outputs {
        println!("{output}");
    }

    Ok(0)
}

fn parse_todo_args(args: &[String]) -> Result<(PathBuf, Vec<String>), TodoError> {
    let default_path = PathBuf::from("todo-data.txt");

    if args.is_empty() {
        return Err(TodoError::Usage(
            "usage: cargo run --bin todo -- [--file path] \"add learn rust\" \"list\"",
        ));
    }

    if args[0] == "--file" {
        if args.len() < 3 {
            return Err(TodoError::Usage(
                "usage: cargo run --bin todo -- [--file path] \"add learn rust\" \"list\"",
            ));
        }

        return Ok((PathBuf::from(&args[1]), args[2..].to_vec()));
    }

    Ok((default_path, args.to_vec()))
}
