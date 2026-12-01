use std::collections::HashMap;

pub(crate) fn run(
    input: &std::path::Path,
    output: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let inputs: Vec<i32> = std::fs::read_to_string(input)?
        .lines()
        .map(|line| line.parse::<i32>())
        .collect::<Result<_, _>>()?;

    let counts = get_counts(&inputs);

    // Get the top 3 most frequent numbers
    let top_3 = counts
        .iter()
        .map(|(&num, &count)| (num, count))
        .collect::<Vec<_>>();
    let mut top_3 = top_3;
    top_3.sort_by(|a, b| b.1.cmp(&a.1));
    let top_3 = top_3.into_iter().take(3).collect::<Vec<_>>();

    // Get the product of the three most common numbers
    let product = top_3.iter().fold(1, |acc, &(num, _)| acc * num);

    std::fs::write(output, product.to_string())?;

    Ok(())
}

fn get_counts(inputs: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    for &input in inputs {
        *counts.entry(input).or_insert(0) += 1;
    }
    counts
}
