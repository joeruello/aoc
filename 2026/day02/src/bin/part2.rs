use common::{Error, Result, bail};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 2)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const ALL: [Waypoint; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    fn idx(self) -> usize {
        self as usize
    }

    fn distance(self, next: Waypoint) -> usize {
        (5 + next.idx() - self.idx()) % 6 + 1
    }
}

impl TryFrom<char> for Waypoint {
    type Error = Error;
    fn try_from(value: char) -> Result<Self> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => bail!("Unknown char {value}"),
        }
    }
}

fn process(input: &str) -> Result<usize> {
    let mut program = [0usize; 6];
    for c in input.trim_end().chars() {
        program[Waypoint::try_from(c)?.idx()] += 1;
    }

    let mut cur = Waypoint::Red;
    let mut d = 0;

    while let Some(next) = Waypoint::ALL
        .into_iter()
        .filter(|w| program[w.idx()] > 0)
        .max_by_key(|&w| cur.distance(w))
    {
        program[next.idx()] -= 1;
        d += cur.distance(next);
        cur = next;
    }

    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process("vrvbvg")?, 33);
        assert_eq!(process("groovyyoyo")?, 55);
        assert_eq!(process("roygbvroygbvroygbv")?, 103);
        Ok(())
    }
}
