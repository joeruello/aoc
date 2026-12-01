use std::collections::HashMap;

use common::Itertools;

fn main() {
    let input: String = common::AocInput::fetch(2026, 1).unwrap().into();
    println!("Output: {}", process(&input));
}

fn process(input: &str) -> i32 {
    let mut freq: HashMap<i32, usize> = HashMap::new();
    input.lines().for_each(|l| {
        let n = l.parse::<i32>().unwrap();
        freq.entry(n).and_modify(|n| *n += 1).or_insert(1);
    });
    freq.into_iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .take(3)
        .map(|(k, _)| k)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() {
        assert_eq!(process(include_str!("./sample.txt")), 186276);
    }
}
