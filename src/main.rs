use minigrep::{Config, run};
use std::{env, process};

fn main() {
    let env_args: Vec<String> = env::args().collect();
    let cfg = Config::new(&env_args).unwrap_or_else(|err| {
        eprintln!("Error: {}", err);
        process::exit(1);
    });
    run(&cfg).unwrap_or_else(|err| {
        eprintln!("Error: {}", err);
        process::exit(1);
    });
}
