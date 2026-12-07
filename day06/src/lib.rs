mod edge;
mod input_line;
mod layout;
mod multimap;
mod node;

use aoclib::parse;
use color_eyre::{Result, eyre::bail};
use std::path::Path;

pub use self::{edge::Edge, input_line::InputLine, layout::Layout, multimap::Multimap, node::Node};

type Id = u32;

pub fn part1(input: &Path) -> Result<()> {
    let mut edges = parse::<InputLine>(input)?.flat_map(InputLine::into_edges);
    let Some(first_edge) = edges.next() else {
        bail!("no edges in list");
    };
    let mut edges = edges.collect();

    // set an arbitrary edge as the zero
    let mut layout = Layout::new(first_edge);
    let success = layout.try_layout(&mut edges, first_edge.0);
    if !success {
        bail!("failed to find an appropriate layout");
    }
    dbg!(&layout);
    todo!("find the center")
}

pub fn part2(input: &Path) -> Result<()> {
    unimplemented!("input file: {:?}", input)
}
