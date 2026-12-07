use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

use common::{Context, Error, Itertools, Result};

#[derive(PartialEq, Eq, Debug, Clone, Copy, Hash)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

#[derive(PartialEq, Eq, Clone, Copy, Hash, Debug)]
struct Microwave {
    state: u32,
}

impl Microwave {
    fn new(state: u32) -> Self {
        Self { state }
    }

    fn press(&mut self, btn: Button) -> Self {
        let next = match btn {
            Button::Append(n) => {
                if self.state == 0 {
                    n
                } else {
                    (self.state * 10) + n
                }
            }
            Button::Mul(n) => self.state * n,
            Button::Div(n) => self.state / n,
            Button::Replace(a, b) => {
                let str = self.state.to_string();
                u32::from_str(&str.replace(&a.to_string(), &b.to_string()))
                    .expect("should always be valid int")
            }
            Button::Oct => {
                u32::from_str(&format!("{:o}", self.state)).expect("should always be valid int")
            }
            Button::Bksp => {
                let str = self.state.to_string();

                if str.len() == 1 {
                    0
                } else {
                    u32::from_str(&str[0..str.len() - 1]).expect("should always be valid int")
                }
            }
        };
        if next <= 9999 {
            self.state = next;
        }
        *self
    }
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim_matches(|c| c == '[' || c == ']');
        let btn = if trimmed == "oct" {
            Self::Oct
        } else if trimmed == "bksp" {
            Self::Bksp
        } else if let Some(stripped) = trimmed.strip_prefix('*') {
            let num = u32::from_str(stripped)?;
            Self::Mul(num)
        } else if let Some(stripped) = trimmed.strip_prefix('/') {
            let num = u32::from_str(stripped)?;
            Self::Div(num)
        } else if trimmed.len() == 1 {
            let num = u32::from_str(trimmed)?;
            Self::Append(num)
        } else {
            let mut iter = trimmed.chars();
            let first = iter
                .next()
                .expect("a digit")
                .to_digit(10)
                .context("Digit parses")?;
            let last = iter
                .last()
                .expect("a digit")
                .to_digit(10)
                .context("Digit parses")?;
            Self::Replace(first, last)
        };
        Ok(btn)
    }
}

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 5)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

fn process(input: &str) -> Result<u32> {
    let mut cache = HashSet::new();
    let buttons = input
        .split_whitespace()
        .filter_map(|b| Button::from_str(b).ok())
        .collect_vec();

    let mut queue = VecDeque::new();
    for btn in buttons.iter() {
        queue.push_back((*btn, Microwave::new(0)));
    }

    while let Some((btn, mut m)) = queue.pop_front() {
        if cache.contains(&(btn, m)) {
            continue;
        }
        cache.insert((btn, m));
        let next = m.press(btn);
        for btn in buttons.iter() {
            queue.push_back((*btn, next));
        }
    }

    let distincts: HashSet<_> = cache.into_iter().map(|(_, m)| m.state).collect();
    Ok(distincts.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_wraps() -> Result<()> {
        assert_eq!(Microwave::new(4096).press(Button::Mul(2)).state, 8192);
        assert_eq!(Microwave::new(8192).press(Button::Mul(2)).state, 8192);
        Ok(())
    }

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 35332647);
        Ok(())
    }
}
