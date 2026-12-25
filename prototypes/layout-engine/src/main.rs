use std::io::BufRead;
// one JSON request per line, one answer per line
fn main() { for l in std::io::stdin().lock().lines() { println!("{}", layout_prototype::answer(&l.unwrap())); } }
