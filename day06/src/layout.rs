use std::collections::{HashMap, VecDeque};

use aoclib::geometry::Direction;

use crate::{Edge, Id, Multimap, Node};

#[derive(Default, Debug)]
pub struct Layout {
    state: HashMap<Id, Node>,
    awaiting_placement: VecDeque<Id>,
}

impl Layout {
    /// Create a new layout. Arbitrarily set `edge.from` as the origin.
    pub fn new(Edge(from, to): Edge) -> Self {
        let root_node = Node::new(from, Default::default());

        let mut out = Self::default();
        out.state.insert(root_node.id, root_node);
        out.awaiting_placement.push_back(to);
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

    /// Attempt to lay out the grid.
    ///
    /// Repeatedly cycle through `self.awaiting_placement`, attempting to place
    /// each node anywhere it might fit. Recurse and backtrack as appropriate to
    /// ensure we explore all possible configurations.
    pub fn try_layout(&mut self, edges: &mut Multimap) -> bool {
        todo!()
    }
}

// /// Recursively attempt to lay out the grid.
// ///
// /// TODO: edges is a BiHashMap, and we walk the layout outwards from the origin
// fn try_layout(edges: &mut Vec<Edge>, layout: &mut Layout) -> bool {
//     let Some(edge) = edges.pop() else {
//         // if we've run out of edges to connect, we're done
//         return true;
//     };

//     for direction in Direction::iter() {
//         if layout.try_connect(edge, direction) {
//             if try_layout(edges, layout) {
//                 return true;
//             }
//             layout.disconnect(edge, direction);
//         }
//     }
//     edges.push(edge);
//     false
// }
