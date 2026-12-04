use std::collections::HashMap;
use std::fs;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day01")?;
    let mut id_counts: HashMap<usize, usize> = HashMap::new();
    for line in input_file.lines() {
        let id = line.parse()?;
        id_counts.entry(id).and_modify(|count| { *count += 1; }).or_insert(1);
    }
    let mut entries: Vec<_> = id_counts.into_iter().collect();
    entries.sort_by_key(|entry| entry.1);

    let most_common: usize = entries.iter().rev().take(3).map(|entry| entry.0).product();
    println!("{most_common}");

    let rarest: usize = entries.iter().take(3).map(|entry| entry.0).product();
    println!("{rarest}");

    Ok(())
}
