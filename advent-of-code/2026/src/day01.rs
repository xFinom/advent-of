use std::num::ParseIntError;
use std::collections::HashMap;
use std::cmp::Reverse;

pub fn parse(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::parse::<u64>)
        .collect()
}

pub fn part_one(numbers: &[u64]) -> u64 {
    let mut frequency = HashMap::new();

    for number in numbers {
        *frequency.entry(number).or_insert(0) += 1;
    }

    let mut frequencies: Vec<(&u64, u64)>  = frequency.clone().into_iter().collect();

    frequencies.sort_by_key(|&(_number, frequency)| Reverse(frequency));

    let most_frequent = &frequencies[..3];

    return most_frequent
        .iter()
        .map(|&(number, _frequency)| number)
        .product();
}

pub fn part_two(numbers: &[u64]) -> u64 {
    let mut frequency = HashMap::new();

    for number in numbers {
        *frequency.entry(number).or_insert(0) += 1;
    }

    let mut frequencies: Vec<(&u64, u64)>  = frequency.clone().into_iter().collect();

    frequencies.sort_by_key(|&(_number, frequency)| frequency);

    let least_frequent = &frequencies[..3];

    return least_frequent
        .iter()
        .map(|&(number, _frequency)| number)
        .product();

}
