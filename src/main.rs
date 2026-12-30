use rao_lang::*;
use std::env;
use std::fs;
use std::io;
use std::io::Write;

fn run_file(fname: &str) -> Result<(), RunError>{
    let src = match fs::read_to_string(fname) {
        Ok(str) => str,
        Err(err) => {
            return Err(RunError::CompileError(format!("Error reading file: {}", err)))
        },
    };

    run(src, true)
}

fn run_repl() {
    let mut again = true;
    while again {
        print!(">> ");
        io::stdout().flush().expect("Error flushing output??");
        let mut src = String::new();
        io::stdin().read_line(&mut src).expect("Failed to read input");

        if src.starts_with("exit") {
            again = false;
        }

        if let Err(e) = run(src, false) {
            eprintln!("{}", e);
        }
    }
}

fn main() {
    let mut args = env::args();

    args.next();

    let Some(fname) = args.next() else {
        run_repl();
        return;
    };

    if let Err(err) = run_file(&fname) {
        eprintln!("{}", err);
    }
}
