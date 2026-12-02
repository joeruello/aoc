use common::{Error, Itertools, Result, bail};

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
            _ => bail!("Unknown char ${value}"),
        }
    }
}

fn process(input: &str) -> Result<usize> {
    let program: Vec<Waypoint> = input
        .trim_end()
        .chars()
        .map(Waypoint::try_from)
        .try_collect()?;

    Ok(std::iter::once(Waypoint::Red)
        .chain(program)
        .tuple_windows()
        .map(|(a, b)| a.distance(b))
        .sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_math() {
        assert_eq!(Waypoint::Red.distance(Waypoint::Orange), 1);
        assert_eq!(Waypoint::Orange.distance(Waypoint::Blue), 3);
        assert_eq!(Waypoint::Blue.distance(Waypoint::Blue), 6);
        assert_eq!(Waypoint::Violet.distance(Waypoint::Blue), 5);
        assert_eq!(Waypoint::Green.distance(Waypoint::Yellow), 5);
    }

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process("obbvb")?, 16);
        assert_eq!(process("roygbv")?, 11);
        assert_eq!(process("vvvvvv")?, 35);
        assert_eq!(process("vbgyor")?, 30);
        Ok(())
    }
}
