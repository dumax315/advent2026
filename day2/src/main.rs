use std::collections::HashMap;
use std::collections::HashSet;
use std::fs::{self};
use std::io::{self};

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    let allowed: HashSet<char> = "roygbv".chars().collect();
    let chs: Vec<char> = input.chars().filter(|x| allowed.contains(x)).collect();
    // println!("{:?}", lines);
    //
    let pattern: Vec<char> = "roygbvroygbv".chars().collect();

    let mut m = HashMap::new();

    for i in 0..6 {
        let mut sub_m = HashMap::new();

        sub_m.insert(pattern[i], 6);
        for j in 1..6 {
            sub_m.insert(pattern[i+j], j);
        }

        m.insert(
            pattern.get(i).unwrap(),
            sub_m,
        );
    }

    // println!("{:#?}", m);

    let mut res = 0;
    
    let mut pos = 'r';

    for i in  0..chs.len() {
        // println!("{}", chs[i]);
        res += m.get(&pos)
            .unwrap()
            .get(&chs[i])
            .unwrap();
        pos = chs[i];
    }

    println!(" result = {res}");

    Ok(())
}
