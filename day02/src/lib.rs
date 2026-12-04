use color::Color;
use color_eyre::Result;
use counter::Counter;
use std::{cmp::Ordering, path::Path};

type Position = u32;

/// Returns the distance to the next specified color
fn next_instance_in(from: Color, to: Color) -> Position {
    match from.cmp(&to) {
        Ordering::Less => to as u8 as Position - from as u8 as Position,
        Ordering::Equal => 6,
        Ordering::Greater => 6 - (from as u8 as Position - to as u8 as Position),
    }
}

pub fn part1(input: &Path) -> Result<()> {
    let input = std::fs::read(input)?;
    let input = input.trim_ascii_end();

    let mut position = 0;
    let mut current_color = Color::Red;

    for instruction in input.iter().copied() {
        let next_color = Color::try_from(instruction)?;
        position += next_instance_in(current_color, next_color);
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
            position += next_instance_in(current_color, target_color);
            current_color = target_color;
            advances -= 1;
        }
        position += 6 * advances;
    }

    println!("distance traversed (pt 2): {position}");
    Ok(())
}
