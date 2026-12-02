use std::fs;

/*
 AoC Day 2

 Waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
 The robot starts at a red waypoint. So, the first few waypoints look like this:

   roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...

 The robot has a program (your puzzle input) which tells it which color of waypoint to go to next. The robot always goes to the
 very next waypoint of the indicated color. So, if the robot were at a red waypoint, an instruction of o would cause it to travel
 a distance of 1 (to the waypoint directly in front of it), while an instruction of r would cause it to travel a distance of 6
 before it found the next red waypoint.

  For example, using ^ to mark the robot's current position, suppose the robot had a program of obbvb:

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
  ^ initial robot position

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
   ^ robot travels distance 1 to next orange waypoint

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
      ^ robot travels distance 3 to next blue waypoint

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
            ^ robot travels distance 6 to next blue waypoint

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
             ^ robot travels distance 1 to next violet waypoint

  roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
                  ^ robot travels distance 5 to next blue waypoint

  After these instructions, the robot has traveled a total distance of 16.

  Part 2
  ______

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

fn part1(instructions: &str) -> usize {

    let mut pos = 'r';
    let mut total = 0;

    // loop thru instructions
    for instr in instructions.trim().chars() {
        total += distance(pos, instr);
        pos = instr;
    }
    total
}

fn part2(input: &str) -> usize {
  let mut instrs: Vec<char> = input.trim().chars().collect();
  instrs.sort_by_key(|&c| (6 - color_index(c)) % 6); // r, v, b, g, y, o

  // pass to distance calc
  let max: String = instrs.into_iter().collect();
  part1(&max)
}

fn main() {
    //let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day02.txt");
    //let input = fs::read_to_string(path).expect("couldn't read input");
    //let instrs = parse(&input);
    let input = fs::read_to_string("../inputs/day02.txt").expect("couldn't read inputs/day02.txt");

    println!("Part 1: Total distance {}", part1(&input));
    println!("Part 2: Maximum distance {}", part2(&input));
}








