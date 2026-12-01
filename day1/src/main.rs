use std::fs::{self};
use std::io::{self};
use std::cmp::Ordering;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
struct Fr {
    num: usize,
    frq: i32,
}

impl Ord for Fr {
    fn cmp(&self, other: &Self) -> Ordering {
        other.frq.cmp(&self.frq)
            .then_with(|| self.num.cmp(&other.num))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for Fr {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}


fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt").unwrap();
    // println!("{:?}", lines);

    let mut frq = [0; 1000];

    for line in input.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        // println!("{words:?}");
        let num = words
            .get(0)
            .expect("expected there to be a number")
            .parse::<i32>()
            .unwrap();

        frq[num as usize]+=1;
    }
    
    let mut nums: Vec<Fr> = frq
        .iter()
        .enumerate()
        .filter(|item| *item.1 > 0)
        .map(|item| Fr {num: item.0, frq: *item.1})
        .collect();

    nums.sort();
    //
    // // This iterates by reference:
    // for item in frq.iter().enumerate() {
    //     let (i, x): (usize, &i32) = item;
    //     println!("array[{i}] = {x}");
    // }

    let mut res = 1;
    for i in 0..3 {
        println!("{:#?}", nums[i]);
        res *= nums[i].num;
    }

    println!("result = {res}");

    let mut res2 = 1;
    for i in 0..3 {
        println!("{:#?}", nums[nums.len() - i - 1]);
        res2 *= nums[nums.len() - i - 1].num;
    }

    println!("result 2 = {res2}");

    Ok(())
}
