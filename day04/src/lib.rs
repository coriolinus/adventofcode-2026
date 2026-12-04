use aoclib::parse;
use color::Color;
use color_eyre::{Result, eyre::Error};
use std::{collections::HashSet, path::Path, str::FromStr};

struct Barcode(Vec<Option<Color>>);

impl TryFrom<&[u8]> for Barcode {
    type Error = Error;

    fn try_from(value: &[u8]) -> std::prelude::v1::Result<Self, Self::Error> {
        let mut colors = Vec::with_capacity(value.len());
        for input in value.iter().copied() {
            colors.push(if input == b'?' {
                None
            } else {
                Some(input.try_into()?)
            });
        }
        Ok(Barcode(colors))
    }
}

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        s.as_bytes().try_into()
    }
}

impl Barcode {
    fn contained_colors(&self) -> HashSet<Color> {
        self.0.iter().copied().flatten().collect()
    }

    /// This barcode is compatible with an instruction set of this size
    fn compatible_with(&self, instruction_len: usize) -> bool {
        let mut specified_colors = vec![None; instruction_len];
        for (idx, maybe_color) in self.0.iter().copied().enumerate() {
            let spec_idx = idx % instruction_len;
            if let Some(color) = maybe_color {
                if specified_colors[spec_idx].is_some_and(|specified| specified != color) {
                    return false;
                }
                specified_colors[spec_idx] = Some(color);
            }
        }
        true
    }

    fn min_instructions(&self) -> usize {
        let contained_colors = self.contained_colors();
        if contained_colors.is_empty() {
            return 1;
        }
        for potential_instructions in self.contained_colors().len()..=self.0.len() {
            if self.compatible_with(potential_instructions) {
                return potential_instructions;
            }
        }
        unreachable!("we'll definitely return by the last iteration above")
    }
}

pub fn part1(input: &Path) -> Result<()> {
    let total_instructions = parse::<Barcode>(input)?
        .map(|barcode| barcode.min_instructions())
        .sum::<usize>();
    println!("total instructions: {total_instructions}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    let mut instructions = std::fs::read(input)?;
    instructions.retain(|byte| !byte.is_ascii_whitespace());
    let barcode = Barcode::try_from(instructions.as_slice())?;
    let min_instructions = barcode.min_instructions();
    println!("min instructions (part2): {min_instructions}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_part1_examples(#[case] barcode: &str, #[case] expected_min_instructions: usize) {
        let barcode = barcode.parse::<Barcode>().unwrap();
        assert_eq!(barcode.min_instructions(), expected_min_instructions);
    }
}
