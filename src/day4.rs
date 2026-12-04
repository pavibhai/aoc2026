use itertools::Itertools;
use crate::day4::Color::{Blue, Green, Orange, Red, Unknown, Violet, Yellow};

pub fn generator(input: &str) -> Barcodes {
    Barcodes::parse(input)
}

pub fn part1(bar_codes: &Barcodes) -> u32 {
    bar_codes.min_instructions()
}

pub fn part2(bar_codes: &Barcodes) -> u32 {
    bar_codes.min_single_instruction()
}

#[derive(Debug, Eq, PartialEq, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Color {
    fn parse(input: char) -> Color {
        match input {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => Unknown
        }
    }
}

pub struct Barcodes {
    list: Vec<Vec<Color>>,
}

impl Barcodes {
    fn parse_code(code: &str) -> Vec<Color> {
        code.chars().map(Color::parse).collect()
    }

    fn parse(input: &str) -> Self {
        let list = input.lines()
            .map(Barcodes::parse_code).collect();
        Self { list }
    }

    fn min_instructions(&self) -> u32 {
        self.list.iter().map(|code| Barcodes::find_least_sequence(code)).sum()
    }

    fn min_single_instruction(&self) -> u32 {
        let code = self.list.iter().flatten().map(|c|c.clone()).collect::<Vec<_>>();
        Barcodes::find_least_sequence(&code)
    }

    fn find_least_sequence(code: &[Color]) -> u32 {
        'length: for l in 1..code.len() {
            for offset in 0..l {
                if !(0..code.len()).step_by(l)
                    .filter_map(|i| {
                        if i + offset < code.len() && &code[i + offset] != &Unknown {
                            Some(&code[i + offset])
                        } else {
                            None
                        }
                    }).all_equal() {
                    continue 'length;
                }
            }
            return l as u32;
        }
        code.len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_generator() {
        let bar_codes = generator(INPUT);
        assert_eq!(bar_codes.list.len(), 6);
    }

    #[test]
    fn test_part1() {
        let c = Barcodes::parse_code("rgbrgbrgbr");
        assert_eq!(3, Barcodes::find_least_sequence(&c));

        let c = Barcodes::parse_code("?rv");
        assert_eq!(2, Barcodes::find_least_sequence(&c));

        let c = Barcodes::parse_code("o??v???y");
        assert_eq!(5, Barcodes::find_least_sequence(&c));

        let bar_codes = generator(INPUT);
        assert_eq!(part1(&bar_codes), 16);
    }

    #[test]
    fn test_part2() {
        let bar_codes = generator("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r");
        assert_eq!(16, part2(&bar_codes));
    }
}