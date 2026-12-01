use std::fs;
use std::collections::HashMap;

// From a series of numbers, find the three most common numbers (and multiply them by each other)
// from the same series, find the three least common and multiply them

fn main() {
    let input = fs::read_to_string("../inputs/day01.txt").expect("couldn't read inputs/day01.txt");

    let mut freq_map = HashMap::new();

    // each `value` is a &str with the newline already removed
    for value in input.lines() {
        let count = freq_map.entry(value).or_insert(0);
        // count is a mutable reference that we simply increment
        *count += 1;
    }

    // transform hasmap to vector, then sort based on value
    let mut entries: Vec<_> = freq_map.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let top = &entries[..3];
    println!("Three most common values: {top:?}");
    let bottom = &entries[entries.len().saturating_sub(3)..];
    println!("Three least common values: {bottom:?}");

    //println!("{entries:?}");
}
