use std::fs;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day04")?;

    let count: usize = input_file.lines().map(count_instructions).sum();
    println!("{count}");

    let mega_code = input_file.lines().fold(String::new(), |mut acc, line| {
        acc.push_str(line);
        acc
    });
    println!("{}", count_instructions(&mega_code));

    Ok(())
}

fn count_instructions(code: &str) -> usize {
    let len = code.len();
    let chars: Vec<_> = code.chars().collect();
    'top: for sub_size in 1..len {
        let num_slices = len / sub_size + if len % sub_size != 0 { 1 } else { 0 };
        let mut merged = vec!['?'; sub_size];
        for i in 0..num_slices {
            for (j, c) in chars.iter().skip(i * sub_size).take(sub_size).enumerate() {
                match (&merged[j], c) {
                    (_, '?') => {},
                    ('?', &c) => merged[j] = c,
                    (m, c) => if m != c { continue 'top },
                }
            }
        }
        return sub_size;
    }
    len
}
