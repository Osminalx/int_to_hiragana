use crate::converter::basic_numbers::convert_basic_number;
use colored::*;
use std::error::Error;

pub fn run(number: String) -> Result<(), Box<dyn Error>> {
    let parsed_number = number.trim().parse::<u32>()?;
    let result = convert_basic_number(parsed_number);

    println!(
        "{}",
        "🌸 Int to Hiragana Converter 🌸".bright_magenta().bold()
    );
    println!();
    println!(
        "{} {}",
        "Input number:".bright_blue().bold(),
        parsed_number.to_string().bright_white().bold()
    );
    println!(
        "{} {}",
        "Hiragana result:".bright_green().bold(),
        result.bright_yellow().bold()
    );
    println!();
    println!("{}", "✨ Conversion complete! ✨".bright_cyan());

    Ok(())
}
