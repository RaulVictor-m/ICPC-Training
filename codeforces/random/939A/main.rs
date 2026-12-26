/*
 * LINK: https://codeforces.com/problemset/problem/939/A
 * NAME: A. Love Triangle
*/

#![allow(unused_imports)]
use std::cmp::{max, min, Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::io::{self, BufWriter, Read, Write};

struct Scanner<'a> {
    iter: std::str::SplitWhitespace<'a>,
}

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
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    let n: usize = sc.next();
    let (mut deg, mut adj) = (vec![0usize; n+1], vec![0usize; n+1]);

    for i in 1..=n {
        let v: usize = sc.next();
        deg[v] += 1;
        adj[i] = v;
    }

    let mut qu = VecDeque::new();
    let mut vis = vec![false; n+1];

    for i in 1..=n {
        if deg[i] == 0 {
            qu.push_back(i);
        }
    }

    while let Some(v) = qu.pop_front() {
        deg[adj[v]] -= 1;
        vis[v] = true;
        if deg[adj[v]] == 0 {
            qu.push_back(adj[v]);
        }
    }

    fn dfs(v: usize, adj: &Vec<usize>, mut vis: &mut Vec<bool>) -> usize {
        if vis[v] { 0 } else { vis[v] = true; dfs(adj[v], &adj, &mut vis) + 1 }
    }

    for i in 1..=n {
        if !vis[i] && dfs(i, &adj, &mut vis) == 3 {
            println!("YES");
            return;
        }
    }

    println!("NO");
}
