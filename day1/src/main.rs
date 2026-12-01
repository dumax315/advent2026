use std::fs::{self};
use std::io::{self};

// fn read_lines(filename: impl AsRef<Path>) -> io::Result<Vec<String>> {
//     let file = File::open(filename)?;
//     let reader = BufReader::new(file);
//     reader.lines().collect()
// }

fn main() -> io::Result<()> {
    // let lines: Vec<String> = read_lines("input.txt")?;
    let input = fs::read_to_string("input.txt").unwrap();
    // println!("{:?}", lines);
    let mut res = 0;

    for line in input.lines() {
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
