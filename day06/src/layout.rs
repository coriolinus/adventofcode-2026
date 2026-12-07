use std::collections::HashMap;

use aoclib::geometry::Direction;
use permutohedron::Heap;

use crate::{Edge, Id, Multimap, Node};

#[derive(Default, Debug)]
pub struct Layout {
    state: HashMap<Id, Node>,
}

impl Layout {
    /// Create a new layout. Arbitrarily set `edge.from` as the origin.
    pub fn new(Edge(from, _): Edge) -> Self {
        let root_node = Node::new(from, Default::default());

        let mut out = Self::default();
        out.state.insert(root_node.id, root_node);
        out
    }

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
        let from_position = self.state[&from].position;
        let to_position = from_position + direction;

        let can_connect = self.state[&from][direction].is_none() && {
            let to = self
                .state
                .entry(to)
                .or_insert_with(|| Node::new(to, to_position));
            to.position == to_position && to[direction.reverse()].is_none()
        };
        if can_connect {
            self.state
                .get_mut(&from)
                .expect("precondition: from always exists")[direction] = Some(to);
            self.state
                .get_mut(&to)
                .expect("can_connect entry API created this if not already present")
                [direction.reverse()] = Some(from);
        }
        can_connect
    }

    /// Disconnect two nodes.
    ///
    /// ## Panics
    ///
    /// Panics in debug mode if the nodes were not previously connected.
    /// Panics if ever attempting to disconnect nodes not in the state.
    ///
    /// ## Postcondition
    ///
    /// Neither node contains the specified connection. If `to` contains no remaining
    /// connections, it is removed from the state.
    fn disconnect(&mut self, Edge(from, to): Edge, direction: Direction) {
        debug_assert_eq!(self.state[&from][direction], Some(to));
        debug_assert_eq!(self.state[&to][direction.reverse()], Some(from));

        let [from, to] = self.state.get_disjoint_mut([&from, &to]);
        let from = from.expect("from must already have existed in the state");
        let to = to.expect("to must already have existed in the state");

        from[direction] = None;
        to[direction] = None;
        if !to.has_connection() {
            let to_id = to.id;
            self.state.remove(&to_id);
        }
    }

    /// Recursively attempt to lay out the grid.
    ///
    /// We know that we're working off of `last_placed`, and that that node
    /// has a definite position in our layout. So we just need to find a configuration
    /// of connections where everything lines up.
    pub fn try_layout(&mut self, edges_map: &mut Multimap, last_placed: Id) -> bool {
        let mut edges = edges_map.edges_for(last_placed);
        debug_assert!(
            edges.len() <= 4,
            "grid can't have more than 4 edges for a node"
        );
        edges.retain(|Edge(_, to)| !self.state.contains_key(to));

        let mut directions = Direction::iter().collect::<Vec<_>>();
        directions.retain(|direction| self.state[&last_placed][*direction].is_none());

        debug_assert!(
            edges.len() <= directions.len(),
            "edges to assign must each have an assignable direction"
        );

        // The general strategy: we've filtered to unplaced edges, and free directions. We know that there are
        // at least as many directions as edges. So try placing edges according to each permutation of directions,
        // and see how that goes.
        let mut direction_permutations = Heap::new(&mut directions);
        while let Some(direction_permutation) = direction_permutations.next_permutation() {
            let mut all_placement_succeeded = true;
            let mut all_recursion_succeded = true;

            for (edge, direction) in edges.iter().zip(direction_permutation.iter()) {
                all_placement_succeeded &= self.try_connect(*edge, *direction);
                if !all_placement_succeeded {
                    break;
                }
            }
            if all_placement_succeeded {
                for edge in edges.iter() {
                    all_recursion_succeded &= self.try_layout(edges_map, edge.1);
                    if !all_recursion_succeded {
                        break;
                    }
                }
            }
            if all_placement_succeeded && all_recursion_succeded {
                return true;
            } else {
                for (edge, direction) in edges.iter().zip(direction_permutation) {
                    self.disconnect(*edge, *direction);
                }
            }
        }

        false
    }
}
