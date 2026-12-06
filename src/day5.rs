use itertools::Itertools;
use crate::day5::Button::Bksp;
use crate::day5::Button::Oct;
use crate::day5::Button::Num;
use crate::day5::Button::{Div, Mul, Replace};

pub fn generator(input: &str) -> Microwave {
    Microwave::parse(input).expect("Unable to parse input")
}

pub fn part1(m: &Microwave) -> u32 {
    m.possible_numbers(3).iter()
        .enumerate()
        .filter_map(|(i, seen)| if *seen { Some(i as u32) } else { None })
        .sum()
}

pub fn part2(m: &Microwave) -> u32 {
    m.all_possible_numbers().iter()
        .enumerate()
        .filter_map(|(i, seen)| if *seen { Some(i as u32) } else { None })
        .sum()
}

#[derive(Debug, PartialEq, Clone)]
enum Button {
    Num(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn parse(input: &str) -> Result<Button, String> {
        match input.strip_circumfix('[', ']') {
            Some("oct") => Ok(Oct),
            Some("bksp") => Ok(Bksp),
            Some(rpl) if rpl.contains("->") => {
                let (l, r) = rpl.split_once("->").ok_or("invalid input")?;
                if l.len() == 1 && r.len() == 1 {
                    Ok(Replace(l.parse().unwrap(), r.parse().unwrap()))
                } else {
                    Err("invalid input".into())
                }
            }
            Some(mul) if mul.starts_with('*') => {
                Ok(Mul(mul.strip_prefix('*')
                    .ok_or("invalid input")?.parse().map_err(|e| format!("{}", e))?))
            }
            Some(mul) if mul.starts_with('/') => {
                Ok(Div(mul.strip_prefix('/')
                    .ok_or("invalid input")?.parse().map_err(|e| format!("{}", e))?))
            }
            Some(digit) => Ok(Num(digit.parse().map_err(|e| format!("{}", e))?)),
            None => Err("invalid input".into()),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn parse(input: &str) -> Result<Microwave, String> {
        let buttons = input.trim()
            .split(' ')
            .map(Button::parse)
            .collect::<Result<_, _>>()?;
        Ok(Microwave {
            buttons,
        })
    }

    fn _press(mut display: u32, button: &Button) -> u32 {
        let prev = display;
        match button {
            Num(digit) => display = (display * 10) + *digit,
            Mul(digit) => display *= digit,
            Div(digit) => display /= digit,
            Replace(d, w) => {
                if d == &display {
                    display = *w;
                } else {
                    display = (0..display.checked_ilog10().unwrap_or(0) + 1)
                        .fold(0u32, |acc, n| {
                            match (display / 10u32.pow(n)) % 10 {
                                v if &v == d => (10u32.pow(n) * w) + acc,
                                v => (10u32.pow(n) * v) + acc,
                            }
                        });
                }
            }
            Oct => {
                display = (0..display.checked_ilog(8).unwrap_or(0) + 1)
                    .fold(0u32, |acc, n| {
                        acc + ((display / 8u32.pow(n)) % 8 * 10u32.pow(n))
                    });
            }
            Bksp => display /= 10,
        }

        if display.checked_ilog10().unwrap_or(0) + 1 > 4 {
            prev
        } else {
            display
        }
    }

    fn possible_numbers(&self, max_presses: u32) -> Vec<bool> {
        let mut result = vec![false; 10000];

        for p in (1..=max_presses).map(|_| self.buttons.iter()).multi_cartesian_product() {
            let n = p.iter().fold(0u32, |acc, button| Self::_press(acc, button));
            result[n as usize] = true;
        }
        result
    }

    fn all_possible_numbers(&self) -> Vec<bool> {
        let mut seen = vec![false; 10000];
        self._all_possible_numbers(0, &mut seen);
        seen
    }

    fn _all_possible_numbers(&self, display: u32, seen: &mut Vec<bool>) {
        if seen[display as usize] {
            return;
        }
        seen[display as usize] = true;
        for button in &self.buttons {
            self._all_possible_numbers(Self::_press(display, button), seen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_generator() {
        let m = generator(INPUT);
        assert_eq!(m.buttons.len(), 6);
        assert_eq!(m.buttons[0], Num(9));
        assert_eq!(m.buttons[1], Mul(9));
        assert_eq!(m.buttons[2], Div(2));
        assert_eq!(m.buttons[3], Replace(1, 9));
        assert_eq!(m.buttons[4], Oct);
        assert_eq!(m.buttons[5], Bksp);
    }

    #[test]
    fn test_part1() {
        let m = generator(INPUT);
        assert_eq!(part1(&m), 4268);
    }

    #[test]
    fn test_part2() {
        let m = generator(INPUT);
        assert_eq!(part2(&m), 35332647);
    }
}