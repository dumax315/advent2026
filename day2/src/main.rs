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
    let mut frq = HashMap::new();

    for i in  0..chs.len() {
        // println!("{}", chs[i]);
        res += m.get(&pos)
            .unwrap()
            .get(&chs[i])
            .unwrap();
        pos = chs[i];
        frq.insert(chs[i], frq.get(&chs[i]).unwrap_or(&0) + 1,);
    }

    println!(" result = {res}");

    println!("pt {frq:#?}");

    let mut res2 = 0;

    for e in frq {

        res2 += e.1 - 1;
    }

    res2 *= 6; 

    res2 += 5 * 3; // switch from r to o, o to y, b to v

    res2 += 4; // switch from y to b

    res2 += 6; // start on an r

   println!("{res2}");




    Ok(())
}
