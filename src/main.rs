use clap::Parser;
use std::fs::read_to_string;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Name of the person to greet
    #[arg(id = "path", default_value_t = String::from("."))]
    path: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() {
    let args = Args::parse();

    println!("Looking in {}!", args.path);

    let file_path = String::from("tests/data/tanya-marnikova.char.md");

    let result = read_to_string(file_path);

    println!("{}", result.unwrap());
}
