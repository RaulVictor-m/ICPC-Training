/*
 * LINK: https://codeforces.com/problemset/problem/653/D
 * NAME: D. Delivery Bears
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

struct Graph {
    adj: Vec<Vec<(usize, usize)>>,
    ini: Vec<usize>,
    cap: Vec<usize>,
    lvl: Vec<usize>,
}

fn add_edge(g: &mut Graph, v: usize, u: usize, c: usize) {
    g.adj[v].push((u, g.cap.len()));
    g.adj[u].push((v, g.cap.len()+1));
    g.cap.extend([c, 0]);
}

fn bfs(g: &mut Graph) -> bool {
    g.lvl.fill(0);
    let mut qu = VecDeque::new();
    qu.push_back(1);
    g.lvl[1] = 1;

    while let Some(v) = qu.pop_front() {
        for &(u, id) in &g.adj[v] {
            if g.lvl[u] == 0 && g.cap[id] > 0 {
                g.lvl[u] = g.lvl[v] + 1;
                qu.push_back(u);
            }
        }
    }

    return g.lvl[g.lvl.len()-1] != 0;
}

fn dfs(g: &mut Graph, v: usize, push: usize) -> usize {
    if push == 0 || v == g.adj.len()-1 {
        return push;
    }

    while let Some(&(u, id)) = g.adj[v].get(g.ini[v]) {
        if g.lvl[v]+1 != g.lvl[u] {
            g.ini[v] += 1;
            continue;
        }

        let flow = dfs(g, u, min(push, g.cap[id]));

        if flow == 0 {
            g.ini[v] += 1;
            continue;
        }

        g.cap[id] -= flow;
        g.cap[id^1] += flow;
        return flow;
    }

    return 0;
}

fn maxflow(g: &mut Graph) -> usize {
    let mut res = 0;
    while bfs(g) {
        g.ini.fill(0);
        loop {
            let flow = dfs(g, 1, 100000000000);
            res += flow;
            if flow == 0 {
                break;
            }
        }
    }
    return res;
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    let (n, m, x) = (sc.usize(), sc.usize(), sc.usize());

    let mut edges = Vec::new();
    for _ in 0..m {
        let (a, b, c) = (sc.usize(), sc.usize(), sc.usize());
        edges.push((a, b, c));
    }

    let scale = 1000000;
    let mut res = 0;
    for k in (0..40).rev().map(|x| 1<<x) {
        let mut g = Graph {
            adj: vec![Vec::new(); n+1],
            ini: vec![0; n+1],
            cap: Vec::new(),
            lvl: vec![0; n+1]
        };

        for &(a, b, c) in &edges {
            add_edge(&mut g, a, b, c*scale/(res|k));
        }

        res = if maxflow(&mut g) >= x { res|k } else { res }
    }

    writeln!(out, "{:.9}", (res*x) as f64 / scale as f64).unwrap();
}
