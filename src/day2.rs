use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use strum::EnumString;

type Input = Vec<Color>;
type Output = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, Hash)]
enum Color {
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
}

impl Color {
    fn dist(&self, other: Color) -> u32 {
        let ds = *self as isize;
        let os = other as isize;
        let diff = os - ds;
        if diff < 1 {
            (diff + 6) as u32
        } else {
            diff as u32
        }
    }
}

#[aoc_generator(day2)]
fn input_generator(input: &str) -> Result<Input> {
    let mut result = vec![];
    for i in 0..input.len() {
        result.push(Color::try_from(&input[i..i + 1])?);
    }
    Ok(result)
}

#[aoc(day2, part1)]
fn part1(input: &Input) -> Result<Output> {
    let mut result = 0;
    let mut prior = Color::Red;
    for c in input {
        result += prior.dist(*c);
        prior = *c;
    }
    Ok(result)
}

#[aoc(day2, part2)]
fn part2(input: &Input) -> Result<Output> {
    let mut counts = input.iter().counts();
    let mut result = 0;
    let mut prior = Color::Red;
    let color_order = [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ];
    for c in &color_order {
        let count = *counts.entry(c).or_default() as u32;
        if count > 0 {
            if c != &Color::Red {
                result += prior.dist(*c);
                result += 6 * (count - 1);
            } else {
                result += 6 * count;
            }
            prior = *c;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke1() -> Result<()> {
        assert_eq!(16, part1(&input_generator("obbvb")?)?);
        Ok(())
    }

    #[test]
    fn smoke2() -> Result<()> {
        assert_eq!(32, part2(&input_generator("rybryb")?)?);
        assert_eq!(33, part2(&input_generator("vrvbvg")?)?);
        assert_eq!(103, part2(&input_generator("roygbvroygbvroygbv")?)?);

        Ok(())
    }
}
