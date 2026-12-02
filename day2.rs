use std::io;
use std::collections::HashMap;

fn main() {
    solve();
}

#[allow(dead_code)]
fn solve() {
    let map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    let mut total: i64 = 0;
    let mut curr = 0;
    let mut path = String::new();
    let _ = io::stdin().read_line(&mut path);

    for c in path.chars() {
        if c == '\n' {
            break;
        }
        let mut dist = (map[&c] + 6 - curr) % 6;
        if dist == 0 {
            dist = 6;
        }
        curr = map[&c];
        total += dist;
    }
    println!("part 1: {}", total);
    curr = 0;
    total = 0;
    let mut char_counts: HashMap<char, usize> = HashMap::new();
    for c in path.chars() {
        *char_counts.entry(c).or_insert(0) += 1;
    }
    for c in "rvbgyo".chars() {
        while let Some(count) = char_counts.get_mut(&c) {
            if *count == 0 {
                break;
            }
            let mut dist = (map[&c] + 6 - curr) % 6;
            if dist == 0 {
                dist = 6;
            }
            curr = map[&c];
            total += dist;
            *count -= 1;
        }
    }
    println!("Part 2: {}", total);
}
