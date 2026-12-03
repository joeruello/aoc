use std::collections::{BTreeSet, VecDeque};

use common::{DirectionOps, Itertools, Result, TooDee, TooDeeOps};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 3)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

fn round_outward(mid2: isize, offset2: isize) -> isize {
    let sum = mid2 + offset2;
    // Only round if sum is odd (i.e. ends in .5); leave exact even divisions untouched!
    let bias = if sum.rem_euclid(2) != 0 && offset2 > 0 {
        1
    } else {
        0
    };
    (sum + bias).div_euclid(2)
}

fn process(input: &str) -> Result<usize> {
    let width = input.chars().position(|c| c == '\n').expect("newline");
    let height = input.replace('\n', "").len() / width;
    let grid = TooDee::from_vec(
        width,
        height,
        input.replace('\n', "").trim().chars().collect(),
    );

    let mut squares = BTreeSet::new();
    let corners: VecDeque<_> = grid.filter_by(|c| *c == '#').collect();

    for (p1, p3) in corners.iter().tuple_combinations() {
        let (x1, y1) = p1;

        let (x3, y3) = p3;

        let mut grid3 = grid.clone();
        grid3[*p1] = '1';
        grid3[*p3] = '3';

        let (mx2, my2) = ((x1 + x3), (y1 + y3));
        let (hx2, hy2) = (
            x3.cast_signed() - x1.cast_signed(),
            (y3.cast_signed() - y1.cast_signed()),
        );

        if (hx2 + hy2).rem_euclid(2) != 0 {
            continue;
        }

        let x2 = round_outward(mx2.cast_signed(), -hy2);
        let y2 = round_outward(my2.cast_signed(), hx2);

        let y4 = round_outward(my2.cast_signed(), -hx2);
        let x4 = round_outward(mx2.cast_signed(), hy2);

        let x2 = if x2 >= 0 {
            x2.cast_unsigned()
        } else {
            continue;
        };

        let x4 = if x4 >= 0 {
            x4.cast_unsigned()
        } else {
            continue;
        };

        let y2 = if y2 >= 0 {
            y2.cast_unsigned()
        } else {
            continue;
        };

        let y4 = if y4 >= 0 {
            y4.cast_unsigned()
        } else {
            continue;
        };

        if x2 >= grid.num_rows() || x4 >= grid.num_rows() {
            continue;
        }

        if y2 >= grid.num_cols() || y4 >= grid.num_cols() {
            continue;
        }

        let p2 = (x2, y2);
        let p4 = (x4, y4);

        let set = BTreeSet::from([*p1, p2, *p3, p4]);

        if set.len() != 4 {
            continue;
        }

        if corners.contains(&p2) && corners.contains(&p3) && corners.contains(&p4) {
            println!("square: {p1:?} {p2:?} {p3:?} {p4:?}");
            squares.insert(set);
        }
    }

    Ok(squares.len())
}

fn print_grid(grid: &TooDee<char>) {
    for y in 0..grid.num_rows() {
        for x in 0..grid.num_cols() {
            print!("{}", grid[(x, y)]);
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample4.txt"))?, 1);
        assert_eq!(process(include_str!("./sample5.txt"))?, 1);
        assert_eq!(process(include_str!("./sample6.txt"))?, 1);
        assert_eq!(process(include_str!("./sample7.txt"))?, 6);
        // assert_eq!(process(include_str!("./sample8.txt"))?, 196);

        assert_eq!(process(include_str!("./sample9.txt"))?, 5);
        Ok(())
    }
}
