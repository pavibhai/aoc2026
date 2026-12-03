pub fn generator(input: &str) -> Forest {
    Forest::parse(input)
}

pub fn part1(forest: &Forest) -> u32 {
    forest.count_grid_squares()
}

pub fn part2(forest: &Forest) -> u32 {
    forest.count_all_squares()
}

pub struct Forest {
    layout: Vec<Vec<bool>>,
}

impl Forest {
    fn height(&self) -> usize {
        self.layout.len()
    }

    fn width(&self) -> usize {
        self.layout[0].len()
    }

    fn parse(input: &str) -> Forest {
        let layout = input.lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect();
        Forest { layout }
    }

    fn count_grid_squares(&self) -> u32 {
        let mut squares = 0;
        for y in 0..self.height() {
            for x in 0..self.width() {
                if self.layout[y][x] {
                    for i in x + 1..self.width() {
                        let side = i - x;
                        if self.layout[y][i]
                            && y + side < self.height()
                            && self.layout[y + side][x]
                            && self.layout[y + side][x + side] {
                            squares += 1;
                        }
                    }
                }
            }
        }
        squares
    }

    fn count_all_squares(&self) -> u32 {
        let mut squares = 0;
        for y in 0..self.height() {
            for x in 0..self.width() {
                if self.layout[y][x] {
                    for i in x + 1..self.width() {
                        for j in y..self.height() {
                            let x_shift = i - x;
                            let y_shift = j - y;
                            if self.layout[j][i]
                                && j + x_shift < self.height()
                                && i >= y_shift
                                && self.layout[j + x_shift][i - y_shift]
                                && y + x_shift < self.height()
                                && x >= y_shift
                                && self.layout[y + x_shift][x - y_shift] {
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }

        squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generator() {
        let f = generator("#...#
.....
.....
.....
#...#");
        assert_eq!(f.height(), 5);
        assert_eq!(f.width(), 5);
    }

    #[test]
    fn test_part1() {
        let f = generator("#...#
.....
.....
.....
#...#");
        assert_eq!(part1(&f), 1);

        let f = generator("#.###
.##.#
##.##
.#.#.
.##.#");
        assert_eq!(part1(&f), 1);

        let f = generator(".##..
.##.#
.....
#.##.
..##.");
        assert_eq!(part1(&f), 2);

        let f = generator("#.#.#
.....
#.#.#
.....
#.#.#");
        assert_eq!(part1(&f), 5);

        let f = generator("#####
#####
#####
#####
#####");
        assert_eq!(part1(&f), 30);
    }

    #[test]
    fn test_part2() {
        let f = generator("#...#
.....
.....
.....
#...#");
        assert_eq!(part2(&f), 1);

        let f = generator(".#...
....#
.....
#....
...#.");
        assert_eq!(part2(&f), 1);

        let f = generator("..#..
.....
#...#
.....
..#..");
        assert_eq!(part2(&f), 1);

        let f = generator("....#..
.......
#......
.......
......#
.......
..#....");
        assert_eq!(part2(&f), 1);

        let f = generator("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#");
        assert_eq!(part2(&f), 6);

        let f = generator("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..");
        assert_eq!(part2(&f), 6);

        let f = generator("#.###
.##.#
##.##
.#.#.
.##.#");
        assert_eq!(part2(&f), 5);

        let f = generator("#######
#######
#######
#######
#######
#######
#######");
        assert_eq!(part2(&f), 196);
    }
}