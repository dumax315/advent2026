use std::{fs, io};

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;
    // println!("{:?}", lines);
    let lines: Vec<String> = input.lines().collect();

    let arr = vec![vec![0; lines]; 0];

    for line in lines {
        let words: Vec<&str> = line.split(' ').collect();
        // println!("{words:?}");
        let num = words
            .get(0)
            .expect("expected there to be a number")
            .parse::<i32>()
            .unwrap();

        frq[num as usize] += 1;
    }

    let nums: Vec<FrequencyEntry> = frq
        .iter()
        .enumerate()
        .filter(|item| *item.1 > 0)
        .map(|item| FrequencyEntry {
            num: item.0,
            frq: *item.1 * -1,
        })
        .collect();

    let mut heap = BinaryHeap::from(nums);

    let mut minheap = BinaryHeap::from_iter(frq.iter().enumerate().filter(|item| *item.1 > 0).map(
        |item| FrequencyEntry {
            num: item.0,
            frq: *item.1,
        },
    ));

    // nums.sort();
    //
    // // This iterates by reference:
    // for item in frq.iter().enumerate() {
    //     let (i, x): (usize, &i32) = item;
    //     println!("array[{i}] = {x}");
    // }

    let mut res = 1;
    for _i in 0..3 {
        let curr = heap.pop().unwrap();
        println!("{:#?}", curr);
        res *= curr.num;
    }

    println!("result = {res}");

    let mut res2 = 1;
    for _i in 0..3 {
        let curr = minheap.pop().unwrap();
        println!("{:#?}", curr);
        res2 *= curr.num;
    }

    println!("result 2 = {res2}");

    Ok(())
}

