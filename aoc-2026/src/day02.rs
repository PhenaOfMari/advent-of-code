use std::collections::HashMap;
use std::fs;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day02")?;
    let pattern = "roygbv";
    let mut instruction_counter: HashMap<char, usize> = HashMap::new();

    let mut location = 0;
    let mut steps = 0;
    for c in input_file.chars() {
        let Some(next) = pattern.find(c) else { break };
        instruction_counter.entry(c).and_modify(|count| *count += 1).or_insert(1);
        let diff = (next + 6 - location) % 6;
        if diff == 0 {
            steps += 6;
        } else {
            steps += diff;
            location = (location + diff) % 6;
        }
    }
    println!("{steps}");

    let optimal_steps: usize = "rvbgyo".chars().map(|c| {
        instruction_counter.get(&c).copied().unwrap_or_default() * 6
    }).sum();
    println!("{}", optimal_steps - 5);

    Ok(())
}