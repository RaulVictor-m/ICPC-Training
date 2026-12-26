/*
 * LINK: https://codeforces.com/problemset/problem/707/B
 * NAME: B. Bakery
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
    fn vec<T: std::str::FromStr>(&mut self, n: usize) -> Vec<T> {
        (0..n).map(|_| self.next()).collect()
    }
    fn usize(&mut self) -> usize { self.next() }
    fn i64(&mut self) -> i64 { self.next() }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    let (n, m, k) = (sc.usize(), sc.usize(), sc.usize());

    let mut adj = vec![Vec::new(); n+1];

    for _ in 0..m {
        let (a, b, w) = (sc.usize(), sc.usize(), sc.usize());
        adj[a].push((b, w));
        adj[b].push((a, w));
    }

    let mut mn: usize = 1 << 60;
    let mut store = vec![false; n+1];
    for _ in 0..k {
        let v = sc.usize();
        store[v] = true;
    }

    for i in 1..=n {
        if (store[i]) {
            for &(u, w) in &adj[i] {
                if !store[u] {
                    mn = min(mn, w);
                }
            }
        }
    }

    println!("{}", if mn == 1 << 60 { -1isize } else { mn as isize });
}
