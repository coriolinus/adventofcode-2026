use aoclib::parse;
use color_eyre::Result;
use counter::Counter;
use std::path::Path;

pub fn part1(input: &Path) -> Result<()> {
    let counts = parse::<u32>(input)?.collect::<Counter<_>>();
    let product = counts
        .k_most_common_ordered(3)
        .into_iter()
        .map(|(id, _count)| id)
        .product::<u32>();
    println!("product of 3 most common ids: {product}");
    Ok(())
}

pub fn part2(input: &Path) -> Result<()> {
    let counts = parse::<u32>(input)?.collect::<Counter<_>>();
    let product = counts
        .most_common()
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _count)| id)
        .product::<u32>();
    println!("product of 3 least common ids: {product}");
    Ok(())
}
