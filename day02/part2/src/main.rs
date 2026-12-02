use std::fs;

/*
 AoC Day 2 Part 2

 Reorder the inputs for the robot waypoints, so that the robot travels as far as possible.

 Solution:

 The waypoint color series is roygbv.

 We know the robot starts at a red waypoint, and then going to a waypoint of the same color
 produces a distance of 6. So firstly, order all red 'r' instructions to the front of the
 sequence.
 
 From the last red waypoint, then go to all violet waypoints.
 Then all blue waypoints.
 Then all green waypoints, then yellow and then orange.

 So reorder all instructions in the priority of r, v, b, g, y and then o.
 And feed the instructions to the part 1 code.

*/

fn main() {
    let input = fs::read_to_string("../../inputs/day02.txt").expect("couldn't read inputs/day02.txt");

    let mut pos = 'r';
    let mut total = 0;

    // max out distance
    let max_instr = maxout_instructions(&input);

    // loop thru instructions
    for instr in max_instr {
        total += distance(pos, instr);
        pos = instr;
    }
    println!("Total distance is {total}");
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

fn maxout_instructions(input: &str) -> Vec<char> {
  let mut instrs: Vec<char> = input.trim().chars().collect();
  instrs.sort_by_key(|&c| (6 - color_index(c)) % 6); // r, v, b, g, y, o
  instrs
}

