/*
 * LINK: https://codeforces.com/gym/106552/problem/F
 * NAME: F. Food Blockade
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

fn solve(es: &[(usize, usize)], n: usize, i1: usize, i2: usize, o1: usize, o2: usize) -> usize {
    let mut g = Graph {
        adj: vec![vec![]; n+3],
        ini: vec![0; n+3],
        cap: vec![],
        lvl: vec![0; n+3],
    };

    for &(a, b) in es {
        add_edge(&mut g, a+1, b+1, 1);
        add_edge(&mut g, b+1, a+1, 1);
    }

    const INF: usize = 1<<60;

    add_edge(&mut g, 1, i1+1, INF);
    add_edge(&mut g, 1, i2+1, INF);
    add_edge(&mut g, o1+1, n+2, INF);
    add_edge(&mut g, o2+1, n+2, INF);

    return maxflow(&mut g);
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut sc = Scanner::new(&input);
    let mut out = BufWriter::new(io::stdout().lock());

    let (n, m) = (sc.usize(), sc.usize());

    let es: Vec<_> = (0..m).map(|_| (sc.usize(), sc.usize())).collect();


    let (a1, a2, b1, b2) = (sc.usize(), sc.usize(), sc.usize(), sc.usize());
    writeln!(out, "{}", min(
            solve(&es, n, a1, b1, a2, b2),
            solve(&es, n, a1, b2, a2, b1)
    )).unwrap();

}
