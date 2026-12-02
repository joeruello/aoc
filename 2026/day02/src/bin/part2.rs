use std::collections::HashMap;

use common::Itertools;

fn main() {
    let input: String = common::AocInput::fetch(2026, 2).unwrap().into();
    println!("Output: {}", process(&input));
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn idx(&self) -> usize {
        match &self {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => 6,
        }
    }

    fn all_waypoints() -> impl Iterator<Item = Waypoint> {
        [
            Waypoint::Red,
            Waypoint::Orange,
            Waypoint::Yellow,
            Waypoint::Green,
            Waypoint::Blue,
            Waypoint::Violet,
        ]
        .into_iter()
    }

    fn distance(&self, next: &Waypoint) -> usize {
        if next.eq(self) {
            6
        } else if next.idx() < self.idx() {
            (6 + (next.idx() as isize - self.idx() as isize)) as usize
        } else {
            next.idx() - self.idx()
        }
    }
}
impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(()),
        }
    }
}

fn process(input: &str) -> usize {
    let mut program = input
        .trim_end()
        .chars()
        .fold(HashMap::new(), |mut freq, char| {
            let w = Waypoint::try_from(char).unwrap();
            freq.entry(w).and_modify(|n| *n += 1).or_insert(1);
            freq
        });

    let mut cur = Waypoint::Red;
    let mut d = 0;

    while !program.is_empty() {
        for next_longest in
            Waypoint::all_waypoints().sorted_by(|a, b| Ord::cmp(&cur.distance(b), &cur.distance(a)))
        {
            if let Some(count) = program.remove(&next_longest) {
                d += cur.distance(&next_longest);
                cur = next_longest;
                if count > 1 {
                    program.insert(next_longest, count - 1);
                }
                break;
            }
        }
    }

    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() {
        assert_eq!(process("vrvbvg"), 33);
        assert_eq!(process("groovyyoyo"), 55);
        assert_eq!(process("roygbvroygbvroygbv"), 103);
    }
}
