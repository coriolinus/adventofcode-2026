use std::collections::{HashMap, HashSet, VecDeque};

use crate::{Edge, Id};

/// A multimap allowing efficient operations on edges in either direction
#[derive(Default)]
pub struct Multimap {
    /// all indices in the storage vector containing the given id as from
    from_indices: HashMap<Id, HashSet<usize>>,
    /// all indices in the storage vector containing the given id as to
    to_indices: HashMap<Id, HashSet<usize>>,
    /// all indices in the storage vector which have been "cleared" (not really)
    empty_indices: VecDeque<usize>,
    /// where the data is actually stored
    storage: Vec<Edge>,
}

impl Multimap {
    /// Get the storage index of the provided edge. Not bidirectional!
    fn idx_of(&self, Edge(from, to): Edge) -> Option<usize> {
        self.from_indices
            .get(&from)?
            .intersection(self.to_indices.get(&to)?)
            .next()
            .copied()
    }

    /// True when an edge or its reverse is present in this map.
    pub fn contains(&self, edge: Edge) -> bool {
        self.idx_of(edge).is_some() || self.idx_of(edge.flip()).is_some()
    }

    /// Insert an edge into this map.
    pub fn insert(&mut self, Edge(from, to): Edge) {
        if self.contains(Edge(from, to)) {
            return;
        }

        let idx;
        if let Some(empty_idx) = self.empty_indices.pop_front() {
            idx = empty_idx;
            self.storage[idx] = Edge(from, to);
        } else {
            idx = self.storage.len();
            self.storage.push(Edge(from, to));
        }

        self.from_indices.entry(from).or_default().insert(idx);
        self.to_indices.entry(to).or_default().insert(idx);
    }

    fn remove_unidirectional(&mut self, edge: Edge) {
        let Some(idx) = self.idx_of(edge) else {
            return;
        };

        let Edge(from, to) = edge;
        self.from_indices.get_mut(&from).map(|set| set.remove(&idx));
        self.to_indices.get_mut(&to).map(|set| set.remove(&idx));
        self.empty_indices.push_back(idx);
    }

    /// Remove an edge from this map.
    pub fn remove(&mut self, edge: Edge) {
        self.remove_unidirectional(edge);
        self.remove_unidirectional(edge.flip());
    }

    /// The number of entries in this map.
    pub fn len(&self) -> usize {
        self.storage.len() - self.empty_indices.len()
    }

    /// Whether or not map is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Produce all edges connecting to the given id.
    ///
    /// All produced edges will be formatted with this id as the "from" field.
    pub fn edges_for(&self, id: Id) -> Vec<Edge> {
        let mut edges = Vec::new();
        if let Some(set) = self.from_indices.get(&id) {
            edges.extend(set.iter().map(|&idx| self.storage[idx]));
        }
        if let Some(set) = self.to_indices.get(&id) {
            edges.extend(set.iter().map(|&idx| self.storage[idx].flip()))
        }
        debug_assert!(edges.iter().all(|edge| edge.0 == id && edge.1 != id));
        edges
    }
}

impl FromIterator<Edge> for Multimap {
    fn from_iter<I: IntoIterator<Item = Edge>>(iter: I) -> Self {
        let mut mm = Self::default();

        let iter = iter.into_iter();
        let lower_bound = iter.size_hint().0;
        // we'll waste a `lower_bound` of space between `from_indices` and `to_indices`;
        // we can't know where precisely the wastage will occur, but in this case, it's
        // small enough we just don't care.
        mm.from_indices.reserve(lower_bound);
        mm.to_indices.reserve(lower_bound);
        mm.storage.reserve(lower_bound);

        for edge in iter {
            mm.insert(edge);
        }

        mm
    }
}
