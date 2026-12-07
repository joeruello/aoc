use std::{collections::HashSet, str::FromStr};

use common::{Context, Error, Itertools, Result};

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
struct Microwave {
    state: u32,
}

impl Microwave {
    fn new(state: u32) -> Self {
        Self { state }
    }

    fn press(&mut self, btn: Button) {
        match btn {
            Button::Append(n) => {
                if self.state == 0 {
                    self.state = n;
                } else {
                    self.state *= 10;
                    self.state += n;
                }
            }
            Button::Mul(n) => {
                self.state *= n;
            }
            Button::Div(n) => {
                self.state /= n;
            }
            Button::Replace(a, b) => {
                let str = self.state.to_string();
                self.state = u32::from_str(&str.replace(&a.to_string(), &b.to_string()))
                    .expect("should always be valid int");
            }
            Button::Oct => {
                self.state = u32::from_str(&format!("{:o}", self.state))
                    .expect("should always be valid int");
            }
            Button::Bksp => {
                let str = self.state.to_string();

                if str.len() == 1 {
                    self.state = 0;
                } else {
                    self.state =
                        u32::from_str(&str[0..str.len() - 1]).expect("should always be valid int");
                }
            }
        }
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
    let buttons = input
        .split_whitespace()
        .filter_map(|b| Button::from_str(b).ok())
        .collect_vec();

    let distinct: HashSet<u32> = std::iter::repeat_n(buttons, 3)
        .multi_cartesian_product()
        .map(|perms| {
            dbg!(&perms);
            let mut m = Microwave::new(0);
            for btn in perms.iter() {
                m.press(*btn);
            }
            m.state
        })
        .collect();

    dbg!(&distinct.clone().iter().sorted().collect_vec());

    Ok(distinct.into_iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 4268);
        Ok(())
    }

    #[test]
    fn it_nines() -> Result<()> {
        let mut microwave = Microwave::new(0);
        microwave.press(Button::Append(9));
        microwave.press(Button::Append(9));
        microwave.press(Button::Mul(9));
        assert_eq!(microwave.state, 891);

        let mut microwave = Microwave::new(0);
        microwave.press(Button::Append(9));
        dbg!(microwave.state);
        microwave.press(Button::Oct);

        dbg!(microwave.state);
        microwave.press(Button::Append(9));

        dbg!(microwave.state);
        assert_eq!(microwave.state, 119);

        Ok(())
    }

    #[test]
    fn it_presses() -> Result<()> {
        let mut microwave = Microwave::new(0);
        microwave.press(Button::Append(7));
        assert_eq!(microwave.state, 7);

        microwave.press(Button::Append(7));
        assert_eq!(microwave.state, 77);

        microwave.press(Button::Mul(2));
        assert_eq!(microwave.state, 154);

        microwave.press(Button::Div(11));
        assert_eq!(microwave.state, 14);

        microwave.press(Button::Replace(1, 4));
        assert_eq!(microwave.state, 44);

        microwave.press(Button::Replace(4, 9));
        assert_eq!(microwave.state, 99);

        microwave.press(Button::Oct);
        assert_eq!(microwave.state, 143);

        microwave.press(Button::Bksp);
        assert_eq!(microwave.state, 14);
        microwave.press(Button::Bksp);
        assert_eq!(microwave.state, 1);
        microwave.press(Button::Bksp);
        assert_eq!(microwave.state, 0);

        Ok(())
    }
}
