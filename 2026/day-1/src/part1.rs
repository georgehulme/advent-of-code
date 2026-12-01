use std::collections::HashMap;

use std::io::Write;

pub fn run(args: &shared::Cli) -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<i32> = shared::get_input_as_int_array(args)?;

    let counts = get_counts(&inputs);

    // Get the top 3 most frequent numbers
    let top_3 = counts
        .iter()
        .map(|(&num, &count)| (num, count))
        .collect::<Vec<_>>();
    let mut top_3 = top_3;
    top_3.sort_by_key(|a| std::cmp::Reverse(a.1));
    let top_3 = top_3.into_iter().take(3).collect::<Vec<_>>();

    // Get the product of the three most common numbers
    #[allow(
        clippy::arithmetic_side_effects,
        reason = "This won't overflow for given inputs"
    )]
    let product = top_3.iter().fold(1, |acc, &(num, _)| acc * num);

    let mut output = shared::get_output_file(args)?;
    write!(output, "{product}")?;

    Ok(())
}

#[allow(
    clippy::arithmetic_side_effects,
    reason = "Counts won't overflow for given inputs"
)]
pub fn get_counts(inputs: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    for &input in inputs {
        *counts.entry(input).or_insert(0) += 1;
    }
    counts
}
