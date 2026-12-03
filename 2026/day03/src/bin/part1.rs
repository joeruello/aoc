use std::collections::BTreeSet;

use common::{Result, TooDee, TooDeeOps};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 3)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

fn process(input: &str) -> Result<usize> {
    let width = input.chars().position(|c| c == '\n').expect("newline");
    let height = input.replace('\n', "").len() / width;
    let grid = TooDee::from_vec(
        width,
        height,
        input.replace('\n', "").trim().chars().collect(),
    );

    let mut corners = BTreeSet::new();

    for y in 0..grid.num_rows() {
        for x in 0..grid.num_cols() {
            print!("{}", grid[(x, y)]);
            if grid[(x, y)] == '#' {
                corners.insert((x, y));
            }
        }
        println!();
    }

    let mut squares = BTreeSet::new();

    // can combine loops maybe tbh
    for corner in corners.iter() {
        let x1 = corner.0;
        let y1 = corner.1;

        let max_bounds = (width - x1).min(height - y1);
        for d in 1..max_bounds {
            let x2 = x1 + d;
            let y2 = y1 + d;
            if grid[(x1, y2)] == '#' && grid[(x2, y1)] == '#' && grid[(x2, y2)] == '#' {
                squares.insert(BTreeSet::from([(x1, x1), (x2, y1), (x1, y2), (x2, y2)]));
            }
        }
    }

    Ok(squares.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 2);
        //assert_eq!(process(include_str!("./sample2.txt"))?, 30);
        assert_eq!(process(include_str!("./sample3.txt"))?, 5);
        Ok(())
    }
}
