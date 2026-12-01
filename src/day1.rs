use itertools::Itertools;

pub fn generator(input: &str) -> Vec<u32> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

pub fn part1(ids: &[u32]) -> u32 {
    count_ids(ids).iter().rev().take(3).product()
}

pub fn part2(ids: &[u32]) -> u32 {
    count_ids(ids).iter().take(3).product()
}

fn count_ids(ids: &[u32]) -> Vec<u32> {
    let max_num = ids.iter().max().unwrap();
    let mut counters = vec![0; *max_num as usize + 1];
    for id in ids {
        counters[*id as usize] += 1;
    }
    counters.iter().enumerate()
        .filter(|(_, times)| **times > 0)
        .sorted_by_key(|(_, times)| **times)
        .map(|(id, _)| id as u32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "57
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
76";

    #[test]
    fn test_generator() {
        let ids = generator(INPUT);
        assert_eq!(ids.len(), 21);
    }

    #[test]
    fn test_part1() {
        let ids = generator(INPUT);
        assert_eq!(part1(&ids), 186276);
    }

    #[test]
    fn test_part2() {
        let ids = generator(INPUT);
        assert_eq!(part2(&ids), 193050);
    }
}