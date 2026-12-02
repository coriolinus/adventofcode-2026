use color_eyre::{
    Result,
    eyre::{Error, eyre},
};
use counter::Counter;
use std::{cmp::Ordering, path::Path};

type Position = u32;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    let input = std::fs::read(input)?;
    let counts = input
        .trim_ascii_end()
        .iter()
        .copied()
        .map(Color::try_from)
        .collect::<Result<Counter<_>>>()?;

    let mut position = 0;
    let mut current_color = Color::Red;

    // there's no choice on a per-color basis: we're always taking the color which
    // takes us the farthest, which is the current, or the next previous
    for target_color in [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ] {
        let mut advances = counts[&target_color] as Position;
        if advances > 0 && !(position == 0 && current_color == Color::Red) {
            // we have to advance to this next color
            position += current_color.next_instance_in(target_color);
            current_color = target_color;
            advances -= 1;
        }
        position += 6 * advances;
    }

    println!("distance traversed (pt 2): {position}");
    Ok(())
}
