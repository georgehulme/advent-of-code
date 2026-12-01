use clap::Parser;

use shared::{Cli, Mode};

mod part1;
mod part2;

fn main() {
    let args = Cli::parse();

    if let Err(e) = match args.mode {
        Mode::Part1 => part1::run(&args),
        Mode::Part2 => part2::run(&args),
    } {
        eprintln!("Error: {e}");
    }
}
