use rao_lang::*;
use std::env;
use std::fs;

fn run_file(fname: &str) -> Result<(), RunError>{
    let src = match fs::read_to_string(fname) {
        Ok(str) => str,
        Err(err) => {
            return Err(RunError::CompileError(format!("Error reading file: {}", err)))
        },
    };

    run(src)
}

fn run_repl() {
    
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
