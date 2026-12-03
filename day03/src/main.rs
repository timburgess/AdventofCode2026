/*

Advent of Code Day 3

The map is a grid where each position either contains a tree (#) or just ground (.).
Your job is to count the number of times that four trees occur exactly at the four corners of a grid-aligned square.

For example, each of these small maps contains one square:

 #...#
 .....
 .....
 .....
 #...#

 .#..#
 .....
 .....
 .#..#
 .....

 .....
 .....
 .##..
 .##..
 .....

 #.###
 .##.#
 ##.##
 .#.#.
 .##.#

 These maps each contain two squares:

 #..#
 .##.
 .##.
 #..#

 #...#
 .....
 ..#.#
 .....
 #.#.#

 #...#..
 .......
 ..#...#
 .......
 #...#..
 .......
 ..#...#

 .##..
 .##.#
 .....
 #.##.
 ..##.

 This map contains 5 squares (four small and one large):

 #.#.#
 .....
 #.#.#
 .....
 #.#.#

 This map contains 30 squares:

 #####
 #####
 #####
 #####
 #####

 Analyze your map of all the trees in the area.

 Part 2
 ------

 -- Part Two ---

 As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees
 be planted in a grid-aligned way. The resulting squares might be rotated!

 Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one square:

 #...#
 .....
 .....
 .....
 #...#

 .#...
 ....#
 .....
 #....
 ...#.

 ..#..
 .....
 #...#
 .....
 ..#..

 ....#..
 .......
 #......
 .......
 ......#
 .......
 ..#....

*/

use std::fs;

// define grid as a vector vector of booleans
struct Grid {
    cells: Vec<Vec<bool>>,
}

impl Grid {
    // construct the grid
    fn parse(text: &str) -> Self {
        let cells = text
            .lines()
            .map(str::trim) // drops any leading indent
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().map(|c| c == '#').collect())
            .collect();
        Grid { cells }
    }

    /// True if (r, c) is inside the grid and is a '#'.
    fn filled(&self, r: usize, c: usize) -> bool {
        self.cells
            .get(r)
            .and_then(|row| row.get(c))
            .copied()
            .unwrap_or(false)
    }

    /// Each square as (row, col, side), where (row, col) is its top-left corner.
    fn squares(&self) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        for (r, row) in self.cells.iter().enumerate() {
            for (c, &on) in row.iter().enumerate() {
                if !on {
                    continue;
                }
                for k in 1..row.len() - c {
                    if self.filled(r, c + k) && self.filled(r + k, c) && self.filled(r + k, c + k) {
                        out.push((r, c, k));
                    }
                }
            }
        }
        out
    }

    /// True if (r, c) is inside the grid and is a '#'. Signed so that
    /// rotated corners falling off the left edge are just "not filled".
    fn filled2(&self, r: isize, c: isize) -> bool {
        if r < 0 || c < 0 {
            return false;
        }
        self.cells
            .get(r as usize)
            .and_then(|row| row.get(c as usize))
            .copied()
            .unwrap_or(false)
    }

    /// Each square as (row, col, dr, dc): a corner and the edge vector
    /// leading to the next corner. dr == 0 means axis-aligned.
    fn squares2(&self) -> Vec<(isize, isize, isize, isize)> {
        let h = self.cells.len() as isize;
        let w = self.cells.iter().map(Vec::len).max().unwrap_or(0) as isize;
        let mut out = Vec::new();

        for r in 0..h {
            for c in 0..w {
                if !self.filled2(r, c) {
                    continue;
                }
                for dc in 1..w - c {
                    for dr in 0..h - r {
                        // Corners: p, p + d, p + rot(d), p + d + rot(d),
                        // where d = (dr, dc) and rot(d) = (dc, -dr).
                        if self.filled2(r + dr, c + dc)
                            && self.filled2(r + dc, c - dr)
                            && self.filled2(r + dr + dc, c + dc - dr)
                        {
                            out.push((r, c, dr, dc));
                        }
                    }
                }
            }
        }
        out
    }
}

fn main() -> std::io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day03.txt");
    let input = fs::read_to_string(path).expect("couldn't read inputs/day02.txt");

    let grid = Grid::parse(&input);
    let squares = grid.squares();
    println!("{} squares", squares.len());
    //for (r, c, k) in squares {
    //    println!("top-left ({r},{c}), side {k}");
    //}

    let squares2 = grid.squares2();
    println!("{} squares", squares2.len());
    //for (r, c, k) in squares {
    //    println!("top-left ({r},{c}), side {k}");
    //}
    Ok(())
}
