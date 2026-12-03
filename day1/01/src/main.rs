use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result; {
    let mut file = File::open("../data.txt")?;
    let mut data = Vec::new();
    file.read_to_string(&mut data)?;
}
