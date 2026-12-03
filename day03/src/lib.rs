use aoclib::geometry::{Direction, Point, tile::Bool};
use color_eyre::Result;
use std::path::Path;

type Map = aoclib::geometry::Map<Bool>;

/// Find all grid_aligned squares in the map, returning the top-left point and the edge length of each
fn find_grid_aligned_squares(map: &Map) -> impl Iterator<Item = (Point, i32)> {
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

/// Find all squares in the map, returning the top-left point and down vector deltas of each.
///
/// Strategy: for each set point, examine the diagonal quadrant extending to the right
/// of that point. For each match, compute the deltas, rotate, and add to both points
/// to perform the test.
fn find_squares(map: &Map) -> impl Iterator<Item = (Point, Point)> {
    // iterate over the points of the map in reading order
    let (up_x, up_y) = Direction::Up.deltas();
    let (down_x, down_y) = Direction::Down.deltas();
    let (right_x, right_y) = Direction::Right.deltas();
    map.project(map.top_left(), down_x, down_y)
        .flat_map(move |left_point| map.project(left_point, right_x, right_y))
        // find potential starting points
        .filter(|point| map[*point] == Bool::True)
        .flat_map(move |first| {
            // this function is about generating the region to the right of the
            // first point. we begin by projecting right from that point.
            // at each step in that projection, we project down (n) and up (n-1),
            // filling the region without escaping the map or duplicating points
            map.project(first, right_x, right_y)
                .enumerate()
                .skip(1)
                .flat_map(move |(steps, on_grid)| {
                    map.project(on_grid, down_x, down_y)
                        .take(steps + 1) // the on-grid point and the successors
                        .chain(map.project(on_grid, up_x, up_y).take(steps).skip(1))
                        .map(move |second| (first, second))
                })
        })
        .filter_map(|(top_left, top_right)| {
            if map[top_right] != Bool::True {
                return None;
            }

            let down_vector = (top_right - top_left).rotate_right();

            // check the other two points
            (map.in_bounds(top_left + down_vector)
                && map.in_bounds(top_right + down_vector)
                && map[top_left + down_vector] == Bool::True
                && map[top_right + down_vector] == Bool::True)
                .then_some((top_left, down_vector))
        })
}

pub fn part1(input: &Path) -> Result<()> {
    let map = <Map as TryFrom<&Path>>::try_from(input)?;
    let n_squares = find_grid_aligned_squares(&map).count();
    println!("squares found (grid_aligned): {n_squares}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    let map = <Map as TryFrom<&Path>>::try_from(input)?;
    let n_squares = find_squares(&map).count();
    println!("squares found (all): {n_squares}");
    Ok(())
}
