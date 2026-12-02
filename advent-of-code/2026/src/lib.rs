use std::{
    fs,
    io,
    path::{Path, PathBuf},
};

pub mod day01;

pub fn input_path(day: u8) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"))
}

pub fn read_input(day: u8) -> io::Result<String> {
    fs::read_to_string(input_path(day))
}
