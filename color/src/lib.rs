use color_eyre::eyre::{Error, eyre};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<u8> for Color {
    type Error = Error;

    #[inline]
    fn try_from(value: u8) -> std::prelude::v1::Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            _ => Err(eyre!("unknown color from integer: {value}")),
        }
    }
}
