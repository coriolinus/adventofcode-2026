use aoclib::{
    geometry::{Direction, Point},
    parse,
};
use color_eyre::{
    Result,
    eyre::{Context as _, Error, OptionExt as _, bail},
};
use iddqd::{IdHashItem, IdHashMap, id_upcast};
use std::{
    ops::{Index, IndexMut},
    path::Path,
    str::FromStr,
};

type Id = u32;

struct InputLine {
    id: Id,
    connections: Vec<Id>,
}

impl FromStr for InputLine {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let (id, rest) = s.split_once('-').ok_or_eyre("invalid input line: no `-`")?;
        let id = id.parse().context("parsing id")?;
        let connections = rest
            .split(',')
            .map(Id::from_str)
            .collect::<Result<_, _>>()
            .context("invalid input line: parsing connections")?;
        let input_line = Self { id, connections };
        if input_line.connections.len() > 4 {
            bail!(
                "too many connections for node: {}",
                input_line.connections.len()
            );
        }
        Ok(input_line)
    }
}

#[derive(Debug, Clone, Copy)]
struct Edge(Id, Id);

impl InputLine {
    fn into_edges(self) -> impl Iterator<Item = Edge> {
        self.connections
            .into_iter()
            .map(move |to| Edge(self.id, to))
    }
}

#[derive(Debug)]
struct Node {
    id: Id,
    position: Option<Point>,
    connections: [Option<Id>; 4],
}

impl Node {
    fn new(id: Id) -> Self {
        Self {
            id,
            position: Default::default(),
            connections: Default::default(),
        }
    }

    fn direction_index(direction: Direction) -> usize {
        match direction {
            Direction::Up => 0,
            Direction::Right => 1,
            Direction::Down => 2,
            Direction::Left => 3,
        }
    }

    fn has_connection(&self) -> bool {
        self.connections.iter().any(Option::is_some)
    }
}

impl Index<Direction> for Node {
    type Output = Option<Id>;

    fn index(&self, index: Direction) -> &Self::Output {
        self.connections.index(Self::direction_index(index))
    }
}

impl IndexMut<Direction> for Node {
    fn index_mut(&mut self, index: Direction) -> &mut Self::Output {
        self.connections.index_mut(Self::direction_index(index))
    }
}

impl IdHashItem for Node {
    type Key<'a> = Id;

    fn key(&self) -> Self::Key<'_> {
        self.id
    }

    id_upcast!();
}

#[derive(Default, Debug)]
struct Layout {
    state: IdHashMap<Node>,
}

impl Layout {
    /// Attempt to connect two nodes.
    ///
    /// The first node of the edge is considered the origin, and the connection
    /// attempt proceeds in the provided direction.
    ///
    /// Returns `true` if it succeeded, meaning that each node was free in the
    /// appropriate direction, and the positions matched.
    ///
    /// On success, both nodes contain the appropriate connection.
    /// On failure, neither node contains the appropriate connection.
    fn try_connect(&mut self, Edge(from, to): Edge, direction: Direction) -> bool {
        let from_position = {
            let mut from = self.state.entry(from).or_insert_with(|| Node::new(from));
            // the very first from point is arbitrarily assigned to the origin
            if from.position.is_none() {
                from.position = Some(Default::default());
            }
            from.position.expect("we just ensured that it was set")
        };
        let can_connect = self
            .state
            .get(&from)
            .is_none_or(|from| from[direction].is_none())
            && self
                .state
                .get(&to)
                .is_none_or(|to| to[direction.reverse()].is_none());
        if can_connect {
            {
                let mut from = self.state.entry(from).or_insert_with(|| Node::new(from));
                from[direction] = Some(to);
            }
            {
                let mut to = self.state.entry(to).or_insert_with(|| Node::new(to));
                to[direction.reverse()] = Some(from);
            }
        }
        can_connect
    }

    /// Disconnect two nodes.
    ///
    /// Panics in debug mode if the nodes were not previously connected.
    ///
    /// Postcondition: neither node contains the specified connection.
    fn disconnect(&mut self, Edge(from, to): Edge, direction: Direction) {
        {
            let mut from = self.state.entry(from).or_insert_with(|| Node::new(from));
            debug_assert_eq!(from[direction], Some(to));
            from[direction] = None;
        }
        {
            let mut to = self.state.entry(to).or_insert_with(|| Node::new(to));
            debug_assert_eq!(to[direction.reverse()], Some(from));
            to[direction.reverse()] = None;
        }
    }
}

/// Recursively attempt to lay out the grid.
///
/// TODO: edges is a BiHashMap, and we walk the layout outwards from the origin
fn try_layout(edges: &mut Vec<Edge>, layout: &mut Layout) -> bool {
    let Some(edge) = edges.pop() else {
        // if we've run out of edges to connect, we're done
        return true;
    };

    for direction in Direction::iter() {
        if layout.try_connect(edge, direction) {
            if try_layout(edges, layout) {
                return true;
            }
            layout.disconnect(edge, direction);
        }
    }
    edges.push(edge);
    false
}

pub fn part1(input: &Path) -> Result<()> {
    let mut edges = parse::<InputLine>(input)?
        .flat_map(InputLine::into_edges)
        .collect();
    let mut layout = Layout::default();
    let success = try_layout(&mut edges, &mut layout);
    if !success {
        bail!("failed to find an appropriate layout");
    }
    dbg!(&layout);
    todo!("find the center")
}

pub fn part2(input: &Path) -> Result<()> {
    unimplemented!("input file: {:?}", input)
}
