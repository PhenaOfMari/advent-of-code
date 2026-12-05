use std::fs;
use std::ops::ControlFlow;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day04")?;

    let count: usize = input_file.lines().map(count_instructions).sum();
    println!("{count}");

    let mega_code = input_file.replace("\n", "");
    println!("{}", count_instructions(&mega_code));

    Ok(())
}

fn count_instructions(code: &str) -> usize {
    let len = code.len();
    let chars: Vec<_> = code.chars().collect();
    (1..len).try_for_each(|chunk_size| {
        let result = chars.chunks(chunk_size).try_fold(vec!['?'; chunk_size], |acc, chunk| {
            chunk.iter().enumerate().try_fold(acc, |mut acc, (i, c)| {
                let merged = match (&acc[i], c) {
                    (_, '?') => true,
                    ('?', &c) => { acc[i] = c; true },
                    (existing, c) => existing == c,
                };
                if merged { ControlFlow::Continue(acc) } else { ControlFlow::Break(()) }
            })
        });
        match result {
            ControlFlow::Continue(_) => ControlFlow::Break(chunk_size),
            ControlFlow::Break(_) => ControlFlow::Continue(())
        }
    }).break_value().unwrap_or(len)
}
