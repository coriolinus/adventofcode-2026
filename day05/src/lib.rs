use aoclib::parse;
use color_eyre::{
    Result,
    eyre::{Context as _, Error, OptionExt as _},
};
use std::{path::Path, str::FromStr};

type Value = u8;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(Value),
    Multiply(Value),
    Divide(Value),
    Substitute(Value, Value),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let s = s
            .strip_prefix('[')
            .ok_or_eyre("no leading '['")?
            .strip_suffix(']')
            .ok_or_eyre("no trailing ']'")?;
        match s {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ if s.starts_with('*') => {
                let value = s[1..].parse().context("parsing multiply")?;
                Ok(Self::Multiply(value))
            }
            _ if s.starts_with('/') => {
                let value = s[1..].parse().context("parsing divide")?;
                Ok(Self::Divide(value))
            }
            _ if s.contains("->") => {
                let (from, to) = s.split_once("->").expect("branch contains this check");
                let from = from.parse().context("parsing substitute, from")?;
                let to = to.parse().context("parsing substitute, to")?;
                Ok(Self::Substitute(from, to))
            }
            value => Ok(Self::Append(value.parse().context("parsing value")?)),
        }
    }
}

#[derive(Default, Debug)]
struct Microwave {
    display: Vec<Value>,
    buttons: Vec<Button>,
}

pub fn part1(input: &Path) -> Result<()> {
    let buttons = std::fs::read_to_string(input)
        .context("reading input file")?
        .split_whitespace()
        .map(|token| Button::from_str(token))
        .collect::<Result<_, _>>()?;
    let mut microwave = Microwave {
        display: Default::default(),
        buttons,
    };
    dbg!(&microwave);
    unimplemented!("input file: {:?}", input)
}

pub fn part2(input: &Path) -> Result<()> {
    unimplemented!("input file: {:?}", input)
}
