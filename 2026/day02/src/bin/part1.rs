use common::Itertools;

fn main() {
    let input: String = common::AocInput::fetch(2026, 2).unwrap().into();
    println!("Output: {}", process(&input));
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
    let program: Vec<Waypoint> = input
        .trim_end()
        .chars()
        .map(Waypoint::try_from)
        .try_collect()
        .unwrap();

    let mut cur = Waypoint::Red;
    let mut d = 0;

    for next in program {
        let dist = cur.distance(&next);
        d += dist;
        cur = next;
    }

    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_math() {
        assert_eq!(Waypoint::Red.distance(&Waypoint::Orange), 1);
        assert_eq!(Waypoint::Orange.distance(&Waypoint::Blue), 3);
        assert_eq!(Waypoint::Blue.distance(&Waypoint::Blue), 6);

        assert_eq!(Waypoint::Violet.distance(&Waypoint::Blue), 5);
        assert_eq!(Waypoint::Green.distance(&Waypoint::Yellow), 5);
    }

    #[test]
    fn it_processes() {
        assert_eq!(process("obbvb"), 16);
        assert_eq!(process("roygbv"), 11);
        assert_eq!(process("vvvvvv"), 35);
        assert_eq!(process("vbgyor"), 30);
    }
}
