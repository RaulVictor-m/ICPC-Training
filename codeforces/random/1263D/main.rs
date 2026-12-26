/*
 * LINK: https://codeforces.com/problemset/problem/1263/D
 * NAME: D. Secret Passwords

*/

#![allow(unused_imports)]
use std::cmp::{max, min, Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{self, BufWriter, Read, Write};
use std::mem::{swap};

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

struct Dsu {
    par: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self{
        Self {
            par: (0..=n+26).collect(),
        }
    }

    fn find(&mut self, v: usize) -> usize {
        if v == self.par[v] { return v; }
        self.par[v] = self.find(self.par[v]);
        return self.par[v];
    }

    fn join(&mut self, a: usize, b: usize) {
        let (pa, pb) = (self.find(a), self.find(b));
        self.par[pb] = pa;
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    let n = sc.usize();
    let mut dsu = Dsu::new(n);

    for i in 1..=n {
        for &c in &sc.next::<String>().into_bytes() {
            dsu.join(((c-b'a') as usize) +n+1, i);
        }
    }

    let mut set = BTreeSet::new();
    for i in 1..=n {
        let r = dsu.find(i);
        set.insert(r);
    }

    println!("{}", set.len());
}
