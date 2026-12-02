use std::fs;

/*
 AoC Day 2 Part 1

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

*/

fn main() {
    let input = fs::read_to_string("../../inputs/day02.txt").expect("couldn't read inputs/day02.txt");

    let mut pos = 'r';
    let mut total = 0;

    // loop thru instructions
    for instr in input.trim().chars() {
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
