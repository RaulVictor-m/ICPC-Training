/*
 * LINK: https://codeforces.com/problemset/problem/2295/E
 * NAME: E. Division Path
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

    for _ in 0..sc.next() {
        let n = sc.next();

        let mut b_3 = [0; 1001];
        let mut cnt = vec![1; n+1];

        let mut ps = vec![(0, 0); 1];
        ps.extend((0..n) .map(|_| (sc.next(), sc.next())));
        ps.sort_unstable();

        for i in 1..=n {
            for j in (1..=ps[i].1).filter(|&x| b_3[x] > 0) {
                cnt[i] = max(cnt[b_3[j]] + 1, cnt[i]);
            }

            b_3[ps[i].1] = i;
        }

        let _ = writeln!(out, "{}", cnt.iter().max().unwrap());
    }
}
