use int_to_hiragana::cli::cli_logic::run;
use std::{env, process};

fn main() {
    let number = env::args()
        .nth(1)
        .expect("Please provide a number as an argument.");

    run(number).unwrap_or_else(|err| {
        eprintln!("Problem running the program: {}", err);
        process::exit(1);
    });
}
