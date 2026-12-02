use common::Result;

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 10)?.into();
    println!("Output: {}", process(&input)?);
    Ok(())
}

fn process(input: &str) -> Result<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_processes() -> Result<()> {
        assert_eq!(process(include_str!("./sample.txt"))?, 10);
        Ok(())
    }
}
