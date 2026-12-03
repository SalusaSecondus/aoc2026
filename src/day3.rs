use anyhow::Result;
use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use std::collections::HashMap;

struct Input {
    map: HashMap<(usize, usize), bool>,
    max: (usize, usize)
}


#[aoc_generator(day3)]
fn parse(input: &str) -> Result<Input> {
    let mut map = HashMap::new();
    let mut max = (0, 0);
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                map.insert((x, y), true);
            }
            max.0 = max.0.max(x);
            max.1 = max.1.max(y)
        }
    }
    Ok(Input{map, max})
}

#[aoc(day3, part1)]
fn part1(input: &Input) -> Result<u32> {
    let max_x = input.max.0;
    let max_y = input.max.1;
    let mut result = 0;
    for x in 0..=max_x {
        for y in 0..=max_y {
            let smax = (max_y-y).min(max_x-x);
            for s in 1..=smax {
                if input.map.contains_key(&(x, y)) &&
                   input.map.contains_key(&(x, y + s)) &&
                   input.map.contains_key(&(x + s, y)) &&
                   input.map.contains_key(&(x + s, y + s)) {
                    result += 1;
                   }
            }
        }
    }

    Ok(result)
}

#[aoc(day3, part2)]
fn part2(input: &Input) -> Result<u32> {
    let max_x = input.max.0;
    let max_y = input.max.1;
    let maxs = max_x.max(max_y);
    let patterns  = (0..=maxs).flat_map(|s| rotations(s as i32)).collect_vec();
    
    let mut result = 0;
    for x in 0..=max_x {
        for y in 0..=max_y {
            let smax = (max_y-y).min(max_x-x);
            for p in &patterns {
                if input.map.contains_key(&((x as i32 + p[0].0) as usize, (y as i32 + p[0].1) as usize)) &&
                   input.map.contains_key(&((x as i32 + p[1].0) as usize, (y as i32 + p[1].1) as usize)) &&
                   input.map.contains_key(&((x as i32 + p[2].0) as usize, (y as i32 + p[2].1) as usize)) &&
                   input.map.contains_key(&((x as i32 + p[3].0) as usize, (y as i32 + p[3].1) as usize)) {
                    result += 1;
                   }
            }
        }
    }
    Ok(result)
}

fn rotations(size: i32) -> Vec<[(i32, i32); 4]> {
    let mut result = vec![];
    for r in 0..size {
        result.push([
            (0,0), (size - r, r),
            (-r, size - r), (size - 2*r, size)
        ]);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() -> Result<()> {
        assert_eq!(part1(&parse("#...#
.....
.....
.....
#...#")?)?, 1);

        assert_eq!(part1(&parse("#.###
.##.#
##.##
.#.#.
.##.#")?)?, 1);

        assert_eq!(part1(&parse(".##..
.##.#
.....
#.##.
..##.")?)?, 2);

        assert_eq!(part1(&parse("#.#.#
.....
#.#.#
.....
#.#.#")?)?, 5);
        Ok(())
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse("<EXAMPLE>")), "<RESULT>");
    // }
}