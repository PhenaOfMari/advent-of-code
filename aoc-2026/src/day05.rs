use std::collections::HashSet;
use std::fs;
use std::num::ParseIntError;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day05")?;
    let buttons: Vec<_> = input_file.lines().next().unwrap_or_default()
        .split(' ').map(|label| &label[1..label.len() - 1]).collect();

    let mut visited = HashSet::new();
    search_depth(&mut visited, &buttons, 3, 0)?;
    let depth3: usize = visited.into_iter().sum();
    println!("{depth3}");

    let mut visited = HashSet::from([0]);
    search(&mut visited, &buttons, 0)?;
    let full: usize = visited.into_iter().sum();
    println!("{full}");

    Ok(())
}

fn search_depth(
    visited: &mut HashSet<usize>,
    buttons: &[&str],
    depth: usize,
    input: usize
) -> Result<(), ParseIntError> {
    match depth {
        0 => Ok(()),
        _ => buttons.iter().try_for_each(|&button| {
            let output = press(button, input)?;
            visited.insert(output);
            search_depth(visited, buttons, depth - 1, output)
        }),
    }
}

fn search(
    visited: &mut HashSet<usize>,
    buttons: &[&str],
    input: usize
) -> Result<(), ParseIntError> {
    buttons.iter().try_for_each(|&button| {
        let output = press(button, input)?;
        if !visited.contains(&output) && output.ilog10() < 4 {
            visited.insert(output);
            search(visited, buttons, output)
        } else {
            Ok(())
        }
    })
}

fn press(button: &str, input: usize) -> Result<usize, ParseIntError> {
    match button {
        "bksp" => Ok(input / 10),
        "oct" => format!("{input:o}").parse(),
        label if label.starts_with("*") => Ok(input * &label[1..].parse()?),
        label if label.starts_with("/") => Ok(input / &label[1..].parse()?),
        label if label.contains("->") => {
            let tokens: Vec<_> = label.split("->").collect();
            format!("{input}").replace(tokens[0], tokens[1]).parse()
        },
        label => Ok(input * 10 + &label.parse()?),
    }
}
