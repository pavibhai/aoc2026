use itertools::Itertools;
use crate::day5::Button::Bksp;
use crate::day5::Button::Oct;
use crate::day5::Button::Num;
use crate::day5::Button::{Div, Mul, Replace};

pub fn generator(input: &str) -> Microwave {
    Microwave::parse(input).expect("Unable to parse input")
}

pub fn part1(m: &Microwave) -> u32 {
    let mut m = m.clone();
    m.possible_numbers(3).iter().copied().sum()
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
    display: u32,
}

impl Microwave {
    fn parse(input: &str) -> Result<Microwave, String> {
        let buttons = input.trim()
            .split(' ')
            .map(Button::parse)
            .collect::<Result<_, _>>()?;
        Ok(Microwave {
            buttons,
            display: 0,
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
                    let mut t = 0;
                    let mut pos = 1;
                    while display > 0 {
                        let v = display % 10;
                        if &v == d {
                            t += pos * w;
                        } else {
                            t += pos * v;
                        }
                        pos *= 10;
                        display /= 10;
                    }
                    display = t;
                }
            }
            Oct => {
                let mut t = 0;
                let mut pos = 1;
                while display > 0 {
                    let v = display % 8;
                    t += pos * v;
                    pos *= 10;
                    display /= 8;
                }
                display = t;
            }
            Bksp => display /= 10,
        }

        if display.checked_ilog10().unwrap_or(0) + 1 > 4 {
            prev
        } else {
            display
        }
    }

    fn press(&mut self, button: &Button) {
        self.display = Self::_press(self.display, button);
    }

    fn clear(&mut self) {
        self.display = 0;
    }

    fn possible_numbers(&mut self, max_presses: u32) -> Vec<u32> {
        let mut result = Vec::new();
        let buttons = self.buttons.clone();

        for p in (1..=max_presses).map(|_| buttons.iter()).multi_cartesian_product() {
            self.clear();
            p.iter().for_each(|button| self.press(button));
            result.push(self.display);
        }

        result.sort_unstable();
        result.dedup();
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

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\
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
        let mut m = generator(INPUT);
        m.press(&Num(9));
        assert_eq!(m.display, 9);
        m.press(&Mul(2));
        assert_eq!(m.display, 18);
        m.press(&Div(2));
        assert_eq!(m.display, 9);
        m.press(&Oct);
        assert_eq!(m.display, 11);
        m.press(&Replace(1, 3));
        assert_eq!(m.display, 33);
        m.press(&Bksp);
        assert_eq!(m.display, 3);

        let m = generator(INPUT);
        assert_eq!(part1(&m), 4268);
    }

    #[test]
    fn test_part2() {
        let m = generator(INPUT);
        assert_eq!(part2(&m), 35332647);
    }
}