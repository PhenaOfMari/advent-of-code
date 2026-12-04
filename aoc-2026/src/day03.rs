use std::fs;

#[test]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = fs::read_to_string("input/day03")?;
    let map: Vec<Vec<_>> = input_file.lines().map(|line| {
        line.chars().collect()
    }).collect();

    println!("{}", check::<false>(&map));
    println!("{}", check::<true>(&map));

    Ok(())
}

fn check<const R: bool>(map: &[Vec<char>]) -> usize {
    let mut squares = 0;
    let num_rows = map.len();
    for i1 in 0..num_rows {
        let row1 = &map[i1];
        for j1 in 0..row1.len() {
            let max_rows = if R { j1 + 1 } else { 1 };
            if row1[j1] == '#' {
                for i2 in i1..num_rows.min(i1 + max_rows) {
                    let row2 = &map[i2];
                    let max_cols = num_rows - i2;
                    for j2 in j1 + 1..row2.len().min(j1 + max_cols) {
                        if row2[j2] == '#' {
                            let h_diff = j2 - j1;
                            let v_diff = i2 - i1;
                            let bottom_left = map[i1 + h_diff][j1 - v_diff] == '#';
                            let bottom_right = map[i2 + h_diff][j2 - v_diff] == '#';
                            if bottom_left && bottom_right {
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    squares
}
