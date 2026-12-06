use std::ops::{Index, IndexMut};

use aoclib::geometry::{Direction, Point};

use crate::Id;

#[derive(Debug)]
pub struct Node {
    pub(crate) id: Id,
    pub(crate) position: Point,
    pub(crate) connections: [Option<Id>; 4],
}

impl Node {
    pub fn new(id: Id, position: Point) -> Self {
        Self {
            id,
            position,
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

    pub fn has_connection(&self) -> bool {
        self.connections.iter().any(Option::is_some)
    }

    pub fn is_full(&self) -> bool {
        self.connections.iter().all(Option::is_some)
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
