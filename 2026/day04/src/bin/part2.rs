use std::{
    collections::VecDeque,
    fmt::{Debug, Display, Write},
};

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
        println!("\nstarting {self} l={}", self.0.len());

        for n in 10..self.0.len() {
            dbg!(n);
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

    let mut queue = VecDeque::from([(code.clone(), pattern.clone())]);

    'outer: while let Some((code, pattern)) = queue.pop_front() {
        for (i, (a, b)) in code.0.iter().zip(pattern.0.iter().cycle()).enumerate() {
            if b.is_none() {
                let mut pos = i + pattern.0.len();
                let mut prev = None;

                let mut p = Barcode(pattern.0.to_vec());
                let mut new_code = Barcode(code.0.to_vec());
                while let Some(cand) = code.0.get(pos) {
                    if let Some(col) = cand {
                        if prev.is_some_and(|prev| *col != prev) {
                            return None;
                        }
                        prev = Some(*col);
                        p.0[i % pattern.0.len()] = prev;
                        new_code.0[i % pattern.0.len()] = prev;
                        new_code.0[pos] = prev;
                    }
                    pos += pattern.0.len();
                }
                if prev.is_none() {
                    p.0[i % pattern.0.len()] = Some(Color::Red);
                }

                queue.push_back((new_code, p));
                continue 'outer;
            } else if a.is_some() && b.is_some() && a != b {
                return None;
            }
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
    let code = input
        .chars()
        .filter(|c| *c != '\n')
        .map(|c| Color::try_from(c).ok())
        .collect::<Barcode>();

    Ok(code.reprint_instructions())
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
