use crate::Id;

#[derive(Debug, Clone, Copy)]
pub struct Edge(pub(crate) Id, pub(crate) Id);

impl Edge {
    pub fn flip(self) -> Self {
        Self(self.1, self.0)
    }
}
