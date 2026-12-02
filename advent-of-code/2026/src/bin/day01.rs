use std::error::Error;

use aoc_2026::{
    day01::{parse, part_one, part_two},
    read_input,
};

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(1)?;
    let numbers = parse(&input)?;

    println!("Part one: {}", part_one(&numbers));
    println!("Part two: {}", part_two(&numbers));

    Ok(())
}
