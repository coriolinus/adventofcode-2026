use std::str::FromStr;

use color_eyre::eyre::{Context as _, Error, OptionExt as _, bail};

use crate::{Edge, Id};

pub struct InputLine {
    pub(crate) id: Id,
    pub(crate) connections: Vec<Id>,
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

impl InputLine {
    pub fn into_edges(self) -> impl Iterator<Item = Edge> {
        self.connections
            .into_iter()
            .map(move |to| Edge(self.id, to))
    }
}
