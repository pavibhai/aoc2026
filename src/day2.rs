use std::collections::HashMap;

const WAY_POINTS: &str = "roygbv";

pub fn generator(input: &str) -> Vec<u32> {
    let m: HashMap<char, u32> = WAY_POINTS.chars().enumerate()
        .map(|(i, c)| (c, i as u32))
        .collect();
    input.trim()
        .chars()
        .map(|c| m[&c]).collect()
}

pub fn part1(program: &[u32]) -> u32 {
    program.iter().fold((0u32, 0u32), |(p, a), n| {
        if *n > p {
            (*n, a + n - p)
        } else {
            (*n, a + WAY_POINTS.len() as u32 + n - p)
        }
    }).1
}

pub fn part2(program: &[u32]) -> u32 {
    let mut counts = vec![0; WAY_POINTS.len()];
    program.iter().for_each(|&c| counts[c as usize] += 1);

    let mut steps = 0;
    let mut lead = 6;

    for idx in (1..=WAY_POINTS.len()).rev() {
        let idx = idx % WAY_POINTS.len();
        if counts[idx] > 0 {
            steps += (counts[idx] - 1) * WAY_POINTS.len() as u32 + lead;
            lead = WAY_POINTS.len() as u32 - 1;
        } else {
            lead -= 1;
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "roygbv";

    #[test]
    fn test_generator() {
        let p = generator(INPUT);
        assert_eq!(p.len(), 6);
    }

    #[test]
    fn test_part1() {
        let p = generator(INPUT);
        assert_eq!(part1(&p), 11);

        let p = generator("vbgyor");
        assert_eq!(part1(&p), 30);

        let p = generator("vvvvvv");
        assert_eq!(part1(&p), 35);
    }

    #[test]
    fn test_part2() {
        let p = generator("rybryb");
        assert_eq!(part2(&p), 32);

        let p = generator("vrvbvg");
        assert_eq!(part2(&p), 33);

        let p = generator("groovyyoyo");
        assert_eq!(part2(&p), 55);

        let p = generator("roygbvroygbvroygbv");
        assert_eq!(part2(&p), 103);
    }
}