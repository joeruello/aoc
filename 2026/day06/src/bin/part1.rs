use std::collections::{HashMap, HashSet};

use common::{Itertools, Result};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 6)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

fn make_edge(a: &str, b: &str) -> Result<(usize, usize)> {
    let a = a.parse::<usize>()?;
    let b = b.parse::<usize>()?;
    if a > b { Ok((a, b)) } else { Ok((b, a)) }
}

fn process(input: &str) -> Result<usize> {
    let edges: HashSet<(usize, usize)> = input
        .lines()
        .flat_map(|l| {
            let (first, rest) = l.split_once('-').unwrap();
            rest.split(',').map(|n| make_edge(first, n).unwrap())
        })
        .collect();

    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
    for (a, b) in edges.iter() {
        connections
            .entry(*a)
            .and_modify(|n| n.push(*b))
            .or_insert(vec![*b]);

        connections
            .entry(*b)
            .and_modify(|n| n.push(*a))
            .or_insert(vec![*a]);
    }

    let mut removed = HashSet::new();

    while connections.len() > 1 {
        for (r, _) in connections.iter().filter(|(k, v)| v.len() < 4) {
            removed.insert(*r);
        }

        let mut c: HashMap<usize, Vec<usize>> = HashMap::new();
        for (a, b) in edges.iter() {
            if !removed.contains(a) {
                c.entry(*a)
                    .and_modify(|n| {
                        if !removed.contains(b) {
                            n.push(*b)
                        }
                    })
                    .or_insert_with(|| {
                        if removed.contains(b) {
                            vec![]
                        } else {
                            vec![*b]
                        }
                    });
            }

            if !removed.contains(b) {
                c.entry(*b)
                    .and_modify(|n| {
                        if !removed.contains(a) {
                            n.push(*a)
                        }
                    })
                    .or_insert_with(|| {
                        if removed.contains(a) {
                            vec![]
                        } else {
                            vec![*a]
                        }
                    });
            }
        }
        connections = c;
    }

    Ok(connections.into_keys().next().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 6);
        Ok(())
    }
}
