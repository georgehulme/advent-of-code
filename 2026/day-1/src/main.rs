use clap::Parser;

mod part1;
mod part2;

/// Mode of operation
#[derive(clap::ValueEnum, Clone)]
enum Mode {
    Part1,
    Part2,
}

#[derive(Parser)]
struct Cli {
    /// Input file path
    #[arg(short, long, value_name = "INPUT")]
    input: std::path::PathBuf,

    // Output file path
    #[arg(short, long, value_name = "OUTPUT")]
    output: std::path::PathBuf,

    /// Mode to run
    #[arg(short, long)]
    mode: Mode,
}

fn main() {
    let args = Cli::parse();

    if let Err(e) = match args.mode {
        Mode::Part1 => part1::run(&args.input, &args.output),
        Mode::Part2 => part2::run(&args.input, &args.output),
    } {
        eprintln!("Error: {e}");
    }
}
