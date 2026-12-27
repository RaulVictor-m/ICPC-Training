/*
 * LINK: https://codeforces.com/problemset/problem/2305/G1
 * NAME: G1. Leaf Fall and a Bird (Easy Version)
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

fn dfs(v: usize, p: usize, rem: &[bool], adj: &[Vec<usize>], ans: &mut [usize]) {
    if rem[v] { ans[v] += 1; }

    for &u in adj[v].iter().filter(|&&x| x != p) {
        ans[u] += ans[v];
        dfs(u, v, rem, adj, ans);
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    for _ in 0..sc.next() {
        let n = sc.next();

        let mut adj = vec![Vec::new(); n+1];
        let vs: Vec<usize> = std::iter::once(0).chain(sc.vec(n)).collect();

        for _ in 0..n-1 {
            let (a, b) = (sc.usize(), sc.usize());
            adj[a].push(b);
            adj[b].push(a);
        }

        // find good root
        let mut deg: Vec<_> = adj.iter().map(|v| v.len()).collect();
        let mut rem = vec![false; n+1];

        let mut qu: VecDeque<_> = adj // getting all leaves
            .iter().enumerate()
            .filter_map(|(i, _)| (deg[i] == 1).then_some(i)).collect();

        let mut last_par = 0;

        while let Some(v) = qu.pop_front() {
            if let Some(&u) = adj[v].iter().find(|&&u| !rem[u] && vs[u] > vs[v]) {
                rem[v] = true;
                last_par = u;

                deg[u] -= 1;
                if deg[u] == 1 {
                    qu.push_back(u);
                }
            }
        }

        let mut ans = vec![0; n+1];
        dfs(last_par, 0, &rem, &adj, &mut ans);

        let (res, _) = ans.iter().skip(1).fold((0, 0), |(cnt, mn), &x|
                if x < mn { (1, x) }
                else if x == mn { (cnt+1, mn) }
                else { (cnt, mn) }
        );

        println!("{}", res);
    }
}
