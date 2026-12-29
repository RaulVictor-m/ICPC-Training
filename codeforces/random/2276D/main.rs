/*
 * LINK: https://codeforces.com/problemset/problem/2276/D
 * NAME: D. Caveman
*/

#![allow(unused_imports)]
use std::cmp::{max, min, Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{self, BufWriter, Read, Write};

struct Scanner<'a> {
    iter: std::str::SplitWhitespace<'a>,
}
#[allow(dead_code)]
impl<'a> Scanner<'a> {
    fn new(s: &'a str) -> Self {
        Self { iter: s.split_whitespace() }
    }
    fn next<T: std::str::FromStr>(&mut self) -> T {
        self.iter.next().unwrap().parse().ok().unwrap()
    }
    fn usize(&mut self) -> usize { self.next() }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    for _ in 0..sc.next() {
        let (n, m) = (sc.usize(), sc.usize());

        let mut deg = vec![0; n+1];
        for _ in 0..m {
            let (a, b) = (sc.usize(), sc.usize());
            deg[a] += 1;
            deg[b] += 1;
        }

        if deg.iter().skip(1).any(|&x| x == 0) {
            let _ = writeln!(out, "Brain Melt");

        } else if n-1 == m && deg.iter().any(|&x| x == n-1) {
            let _ = writeln!(out, "2");

        } else {
            let _ = writeln!(out, "Many");
        }
    }
}
