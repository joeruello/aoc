use std::collections::HashMap;

use common::Itertools;

fn main() {
    let input: String = common::AocInput::fetch(2026, 1).unwrap().into();
    println!("Output: {}", process(&input));
}

fn process(input: &str) -> i32 {
    input
        .lines()
        .fold(HashMap::new(), |mut freq, line| {
            let n = line.parse::<i32>().unwrap();
            freq.entry(n).and_modify(|n| *n += 1).or_insert(1);
            freq
        })
        .into_iter()
        .sorted_by(|a, b| Ord::cmp(&a.1, &b.1))
        .take(3)
        .map(|(k, _)| k)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() {
        assert_eq!(process(include_str!("./sample.txt")), 193050);
    }
}
