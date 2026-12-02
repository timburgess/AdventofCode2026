use std::fs;

// From a series of numbers, find the three most common numbers (and multiply them by each other)
// from the same series, find the three least common and multiply them

fn main() {
    let input = fs::read_to_string("../inputs/day02.txt").expect("couldn't read inputs/day02.txt");

    let mut pos = 'r';
    let mut total = 0;

    // loop thru instructions
    for instr in input.trim().chars() {
        total += distance(pos, instr);
        pos = instr;
        println!("{instr}:{total}");
    }
    println!("Total is {total}");
}

// implemented as a lookup table
fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown colour: {c:?}"),
    }
}

fn distance(current: char, next: char) -> usize {
    // always a distance of 6 to the next waypoint of the same color
    if current == next { return 6 }

    let from = color_index(current);
    let to = color_index(next);
    (to + 5 - from) % 6 + 1
}
