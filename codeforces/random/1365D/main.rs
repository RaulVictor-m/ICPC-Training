/*
 * LINK: https://codeforces.com/problemset/problem/1365/D
 * NAME: D. Solve The Maze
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
    // let mut out = BufWriter::new(io::stdout().lock());

    'test: for _ in 0..sc.next() {
        let (n, m) = (sc.next(), sc.next());

        let mut vis = [[1usize; 55]; 55];
        let mut qu = VecDeque::new();

        for i in 1..=n {
            let line = sc.next::<String>().into_bytes();

            for (j, &c) in line.iter().enumerate() {
                vis[i][j+1] = match c {
                    b'B' => 2,
                    b'G' => 3,
                    b'#' => 1,
                    _ => 0
                };
            }
        }

        if !vis.iter().flatten().any(|&x| x == 3) {
            println!("Yes");
            continue 'test;
        }

        for i in 1..=n {
            for j in 1..=m {
                if vis[i][j] == 2 {
                    for i in i-1..=i+1 {
                        if vis[i][j] == 3 || (i, j) == (n, m) {
                            println!("No");
                            continue 'test;
                        }
                        vis[i][j] = max(1, vis[i][j]);
                    }
                    for j in j-1..=j+1 {
                        if vis[i][j] == 3 || (i, j) == (n, m) {
                            println!("No");
                            continue 'test;
                        }
                        vis[i][j] = max(1, vis[i][j]);
                    }
                }
            }
        }

        qu.push_back((n, m));
        vis[n][m] = 1;
        while let Some((i, j)) = qu.pop_front() {
            for i in i-1..=i+1 {
                if vis[i][j] == 0 || vis[i][j] == 3 {
                    vis[i][j] = 1;
                    qu.push_back((i, j));
                }
            }

            for j in j-1..=j+1 {
                if vis[i][j] == 0 || vis[i][j] == 3 {
                    vis[i][j] = 1;
                    qu.push_back((i, j));
                }
            }
        }

        if vis.iter().flatten().any(|&x| x == 3) {
            println!("No");
        } else {
            println!("Yes");
        }

    }
}
