use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn read_lines(filename: impl AsRef<Path>) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    reader.lines().collect()
}

fn main() -> io::Result<()> {
    let lines: Vec<String> = read_lines("input.txt")?;
    // println!("{:?}", lines);
    let mut res = 0;

    for line in lines {
        let words: Vec<&str> = line.split(' ').collect();
        println!("{words:?}");
        res += words
            .get(1)
            .expect("expected there to be a second word")
            .parse::<i32>()
            .unwrap();
    }

    println!("{res}");

    Ok(())
}
