use hmm_core::parsing::load_fixture;
use std::env;
use std::eprintln;
use std::println;
use std::process;

fn main() {
    let mut args = env::args();
    let _program = args.next(); // binary path itself

    let Some(path) = args.next() else {
        eprintln!("Usage: just dev <path/to/file.json>");
        process::exit(2);
    };

    println!("Received path: {path}");

    match load_fixture(&path) {
        Ok(fixture) => {
            println!("Loaded '{path}");
            println!("K: {}", fixture.model.K);
        }
        Err(err) => {
            eprintln!("Error: {err}");
            process::exit(1);
        }
    }
}
