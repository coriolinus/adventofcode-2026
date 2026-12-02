use color_eyre::{
    Result,
    eyre::{Error, eyre},
};
use std::{cmp::Ordering, path::Path};

type Position = u32;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Color {
    type Error = Error;

    #[inline]
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            _ => Err(eyre!("unknown color from integer: {value}")),
        }
    }
}

impl Color {
    /// Returns the distance to the next specified color
    fn next_instance_in(self, other: Self) -> Position {
        match self.cmp(&other) {
            Ordering::Less => other as u8 as Position - self as u8 as Position,
            Ordering::Equal => 6,
            Ordering::Greater => 6 - (self as u8 as Position - other as u8 as Position),
        }
    }
}

pub fn part1(input: &Path) -> Result<()> {
    let input = std::fs::read(input)?;
    let input = input.trim_ascii_end();

    let mut position = 0;
    let mut current_color = Color::Red;

    for instruction in input.iter().copied() {
        let next_color = Color::try_from(instruction)?;
        position += current_color.next_instance_in(next_color);
        current_color = next_color;
    }

    println!("distance traversed: {position}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    unimplemented!("input file: {:?}", input)
}
