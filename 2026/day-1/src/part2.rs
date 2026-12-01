use std::io::Write;

pub fn run(args: &shared::Cli) -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<i32> = shared::get_input_as_int_array(args)?;

    let counts = crate::part1::get_counts(&inputs);

    // Get the 3 least common numbers
    let mut least_3 = counts
        .iter()
        .map(|(&num, &count)| (num, count))
        .collect::<Vec<_>>();
    least_3.sort_by_key(|a| a.1);
    let least_3 = least_3.into_iter().take(3).collect::<Vec<_>>();

    // Get the product of the three least common numbers
    #[allow(
        clippy::arithmetic_side_effects,
        reason = "This won't overflow for given inputs"
    )]
    let product = least_3.iter().fold(1, |acc, &(num, _)| acc * num);

    let mut output = shared::get_output_file(args)?;
    write!(output, "{product}")?;

    Ok(())
}
