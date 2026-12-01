use clap::Parser;

use std::collections::HashMap;

mod part1;
mod part2;

/// Mode of operation
enum Mode {
    Part1,
    Part2,
}

#[derive(Parser)]
struct Cli {
    /// Input file path
    #[arg(short, long)]
    input: &'static std::path::Path,

    // Output file path
    #[arg(short, long)]
    output: &'static std::path::Path,

    /// Mode to run
    #[arg(short, long)]
    mode: Mode,
}

fn main() {
    let args = Cli::parse();

    match args.mode {
        Mode::Part1 => part1::run(args.input, args.output),
        Mode::Part2 => part2::run(args.input, args.output),
    }
}
