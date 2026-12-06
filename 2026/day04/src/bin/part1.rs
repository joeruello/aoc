use std::fmt::{Debug, Display, Write};

use common::{Error, Result, bail};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 4)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const ALL: [Color; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];
}

impl Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        })
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Hash)]
struct Barcode(Vec<Option<Color>>);

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in &self.0 {
            match c {
                Some(c) => Display::fmt(&c, f)?,
                None => f.write_char('?')?,
            }
        }
        Ok(())
    }
}

impl FromIterator<Option<Color>> for Barcode {
    fn from_iter<I: IntoIterator<Item = Option<Color>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Barcode {
    fn reprint_instructions(&self) -> usize {
        println!("\nstarting {self}");

        for n in 1..self.0.len() + 1 {
            let pattern = Barcode(self.0[0..n].to_vec());
            if let Some(p) = check_inner(self, &pattern) {
                println!("Found {p} length={}", p.0.len());
                return p.0.len();
            }
        }
        unreachable!()
    }
}

fn check_inner(code: &Barcode, pattern: &Barcode) -> Option<Barcode> {
    if code.0.iter().all(|c| c.is_none()) {
        return Some(pattern.clone());
    }

    for (i, (a, b)) in code.0.iter().zip(pattern.0.iter().cycle()).enumerate() {
        if b.is_none() {
            return Color::ALL
                .into_iter()
                .filter(|color| code.0.contains(&Some(*color)))
                .find_map(|c| {
                    let mut p = Barcode(pattern.0.to_vec());
                    p.0[i] = Some(c);

                    check_inner(code, &p)
                });
        } else if a.is_some() && b.is_some() && a != b {
            return None;
        }
    }

    Some(pattern.clone())
}

impl TryFrom<char> for Color {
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
    Ok(input
        .lines()
        .map(|l| {
            l.trim_end()
                .chars()
                .map(|c| Color::try_from(c).ok())
                .collect::<Barcode>()
        })
        .map(|b| b.reprint_instructions())
        .sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 16);
        Ok(())
    }
}
