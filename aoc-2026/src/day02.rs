use std::fs;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day02")?;
    let pattern = "roygbv";
    let len = pattern.len();
    let mut instruction_count = 0;

    let mut location = 0;
    let mut steps = 0;
    for c in input_file.chars() {
        let Some(next) = pattern.find(c) else { break };
        instruction_count += 1;
        let diff = (next + len - location) % len;
        if diff == 0 {
            steps += len;
        } else {
            steps += diff;
            location = (location + diff) % len;
        }
    }
    println!("{steps}");

    let optimal = instruction_count * len - len + 1;
    println!("{optimal}");

    Ok(())
}
