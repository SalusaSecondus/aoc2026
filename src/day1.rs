use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type Input = Vec<u64>;
type Output = u64;

#[aoc_generator(day1)]
fn input_generator(input: &str) -> Result<Input> {
    let mut result = vec![];
    for l in input.lines() {
        result.push(l.parse()?);
    }
    Ok(result)
}

#[aoc(day1, part1)]
fn part1(input: &Input) -> Result<Output> {
    let counts = input.iter().counts();

    Ok(counts
        .iter()
        .k_largest_by(3, |a, b| a.1.cmp(b.1))
        .map(|v| **v.0)
        .product())
}

#[aoc(day1, part2)]
fn part2(input: &Input) -> Result<Output> {
    let counts = input.iter().counts();

    Ok(counts
        .iter()
        .k_smallest_by(3, |a, b| a.1.cmp(b.1))
        .map(|v| **v.0)
        .product())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn smoke1() -> Result<()> {
        assert_eq!(part1(&input_generator(SAMPLE)?)?, 186276);

        Ok(())
    }

    #[test]
    fn smoke2() -> Result<()> {
        assert_eq!(part2(&input_generator(SAMPLE)?)?, 193050);

        Ok(())
    }
}
