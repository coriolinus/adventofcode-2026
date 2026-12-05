use color_eyre::{
    Result,
    eyre::{Context as _, Error, OptionExt as _},
};
use std::{
    collections::{HashSet, VecDeque},
    path::Path,
    str::FromStr,
};

type Digit = u8;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(Digit),
    Multiply(Digit),
    Divide(Digit),
    Substitute(Digit, Digit),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let s = s
            .strip_prefix('[')
            .ok_or_eyre("no leading '['")?
            .strip_suffix(']')
            .ok_or_eyre("no trailing ']'")?;
        match s {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ if s.starts_with('*') => {
                let value = s[1..].parse().context("parsing multiply")?;
                Ok(Self::Multiply(value))
            }
            _ if s.starts_with('/') => {
                let value = s[1..].parse().context("parsing divide")?;
                Ok(Self::Divide(value))
            }
            _ if s.contains("->") => {
                let (from, to) = s.split_once("->").expect("branch contains this check");
                let from = from.parse().context("parsing substitute, from")?;
                let to = to.parse().context("parsing substitute, to")?;
                Ok(Self::Substitute(from, to))
            }
            value => Ok(Self::Append(value.parse().context("parsing value")?)),
        }
    }
}

#[derive(Default, Debug)]
struct Microwave {
    display: Vec<Digit>,
    buttons: Vec<Button>,
}

fn digits_to_value(digits: &[u8]) -> u32 {
    let mut total = 0;
    for digit in digits.iter().copied() {
        total *= 10;
        total += digit as u32;
    }
    total
}

impl Microwave {
    fn from_buttons(buttons: Vec<Button>) -> Self {
        Self {
            display: vec![0],
            buttons,
        }
    }

    fn clear(&mut self) {
        self.display.clear();
        self.display.push(0);
    }

    fn display(&self) -> u32 {
        digits_to_value(&self.display)
    }

    fn set_display(&mut self, mut value: u32) {
        self.display.clear();
        while value > 0 {
            self.display.push((value % 10) as u8);
            value /= 10;
        }
        self.display.reverse();
        if self.display.is_empty() {
            self.display.push(0);
        }
    }

    fn push_button(&mut self, idx: usize) {
        // out of range -> no effect
        // this API makes it easier to iterate over 0, 1, 2 button presses
        let Some(button) = self.buttons.get(idx) else {
            return;
        };
        match *button {
            Button::Append(d) => self.display.push(d),
            Button::Backspace => {
                self.display.pop();
            }
            Button::Substitute(from, to) => self.display.iter_mut().for_each(|digit| {
                if *digit == from {
                    *digit = to
                }
            }),
            Button::Multiply(m) => {
                self.set_display(self.display() * m as u32);
            }
            Button::Divide(d) => self.set_display(self.display() / d as u32),
            Button::Octal => {
                let mut value = self.display();
                let mut digits = Vec::new();
                while value > 0 {
                    digits.push((value % 8) as u8);
                    value /= 8;
                }
                digits.reverse();
                self.set_display(digits_to_value(&digits));
            }
        }
    }
}

// too low: 8582
pub fn part1(input: &Path) -> Result<()> {
    let buttons = std::fs::read_to_string(input)
        .context("reading input file")?
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<_, _>>()?;
    let mut microwave = Microwave::from_buttons(buttons);

    let mut reachable_values = HashSet::new();
    for first in 0..=microwave.buttons.len() {
        for second in 0..=microwave.buttons.len() {
            for third in 0..=microwave.buttons.len() {
                microwave.clear();
                microwave.push_button(first);
                microwave.push_button(second);
                microwave.push_button(third);
                reachable_values.insert(microwave.display());
            }
        }
    }

    let sum_reachable_values = reachable_values.iter().copied().sum::<u32>();
    println!("sum of reachable values in up to 3 presses: {sum_reachable_values}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    let buttons = std::fs::read_to_string(input)
        .context("reading input file")?
        .split_whitespace()
        .map(Button::from_str)
        .collect::<Result<_, _>>()?;
    let mut microwave = Microwave::from_buttons(buttons);

    let mut reachable_values = HashSet::new();
    // (value, operation_idx)
    let mut operations_queue = VecDeque::new();

    reachable_values.insert(0);
    operations_queue.extend((0..microwave.buttons.len()).map(|idx| (0, idx)));
    while let Some((mut value, operation_idx)) = operations_queue.pop_front() {
        microwave.set_display(value);
        microwave.push_button(operation_idx);
        value = microwave.display();
        if value <= 9999 {
            let new = reachable_values.insert(value);
            if new {
                operations_queue.extend((0..microwave.buttons.len()).map(|idx| (value, idx)));
            }
        }
    }

    let sum_reachable_values = reachable_values.iter().copied().sum::<u32>();
    println!("sum of reachable values in unlimited presses: {sum_reachable_values}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_octal_example() {
        let mut microwave = Microwave::from_buttons(vec![Button::Octal]);
        microwave.set_display(123);
        microwave.push_button(0);
        assert_eq!(microwave.display(), 173);
        microwave.push_button(0);
        assert_eq!(microwave.display(), 255);
    }
}
