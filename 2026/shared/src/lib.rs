use clap::Parser;

/// Mode of operation
#[derive(clap::ValueEnum, Clone)]
pub enum Mode {
    Part1,
    Part2,
}

#[derive(Parser)]
pub struct Cli {
    /// Input file path
    #[arg(short, long, value_name = "INPUT")]
    pub input: std::path::PathBuf,

    /// Output file path
    #[arg(short, long, value_name = "OUTPUT")]
    pub output: std::path::PathBuf,

    /// Mode to run
    #[arg(short, long)]
    pub mode: Mode,
}

/// # Errors
/// Returns an error if the input file cannot be opened.
pub fn get_input_file(cli: &Cli) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    std::fs::File::open(&cli.input).map_err(|e| Box::new(e).into())
}

/// # Errors
/// Returns an error if the input file cannot be read as a string or if any line cannot be parsed as an integer.
pub fn get_input_as_int_array(cli: &Cli) -> Result<Vec<i32>, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(&cli.input)?;
    content
        .lines()
        .map(|line| line.parse::<i32>().map_err(|e| Box::new(e).into()))
        .collect()
}

/// # Errors
/// Returns an error if the output file cannot be created or opened.
pub fn get_output_file(cli: &Cli) -> Result<std::fs::File, Box<dyn std::error::Error>> {
    std::fs::File::create(&cli.output).map_err(|e| Box::new(e).into())
}
