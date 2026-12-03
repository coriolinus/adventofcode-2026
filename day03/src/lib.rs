use aoclib::geometry::{Direction, Point, tile::Bool};
use color_eyre::Result;
use std::path::Path;

type Map = aoclib::geometry::Map<Bool>;

/// Find all squares in the map, returning the top-left point and the edge length of each
fn find_squares(map: &Map) -> impl Iterator<Item = (Point, i32)> {
    // iterate over the points of the map in reading order
    let (down_x, down_y) = Direction::Down.deltas();
    let (right_x, right_y) = Direction::Right.deltas();
    map.project(map.top_left(), down_x, down_y)
        .flat_map(move |left_point| map.project(left_point, right_x, right_y))
        // find potential starting points
        .filter(|point| map[*point] == Bool::True)
        // find potential 2nd points
        .flat_map(move |first| {
            map.project(first, right_x, right_y)
                .skip(1)
                .map(move |second| (first, second))
        })
        .filter_map(move |(top_left, top_right)| {
            // ensure the top-right point is set before continuing
            if map[top_right] != Bool::True {
                return None;
            }
            let edge_length = (top_right - top_left).manhattan();

            // check the other two points
            let down_deltas = (down_x * edge_length, down_y * edge_length);
            (map.in_bounds(top_left + down_deltas)
                && map.in_bounds(top_right + down_deltas)
                && map[top_left + down_deltas] == Bool::True
                && map[top_right + down_deltas] == Bool::True)
                .then_some((top_left, edge_length))
        })
}

pub fn part1(input: &Path) -> Result<()> {
    let map = <Map as TryFrom<&Path>>::try_from(input)?;
    let n_squares = find_squares(&map).count();
    println!("squares found: {n_squares}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    unimplemented!("input file: {:?}", input)
}
