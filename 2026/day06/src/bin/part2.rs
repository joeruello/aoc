use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

use common::{Error, Result};

fn main() -> Result<()> {
    let input: String = common::AocInput::fetch(2026, 6)?.into();
    println!("Output: {:?}", process(&input)?);
    Ok(())
}

fn make_edge(a: &str, b: &str) -> Result<(usize, usize)> {
    let a = a.parse::<usize>()?;
    let b = b.parse::<usize>()?;
    if a > b { Ok((a, b)) } else { Ok((b, a)) }
}

struct Graph {
    connections: HashMap<usize, Vec<usize>>,
}

impl FromStr for Graph {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let edges: HashSet<(usize, usize)> = s
            .lines()
            .flat_map(|l| {
                let (first, rest) = l.split_once('-').unwrap();
                rest.split(',').map(|n| make_edge(first, n).unwrap())
            })
            .collect();

        let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();
        for &(a, b) in edges.iter() {
            connections.entry(a).or_default().push(b);
            connections.entry(b).or_default().push(a);
        }

        Ok(Self { connections })
    }
}

impl Graph {
    fn neighbours(&self, p: usize) -> &[usize] {
        &self.connections[&p]
    }

    fn corners(&self) -> impl Iterator<Item = usize> {
        self.connections
            .iter()
            .filter(|(_, ns)| ns.len() == 2)
            .map(|(&k, _)| k)
    }

    fn positions(&self) -> HashMap<usize, (i32, i32)> {
        let degree = |n: usize| self.neighbours(n).len();
        let mut current = self.corners().next().unwrap();
        let mut pos = HashMap::from([(current, (0, 0))]);
        let mut queue = VecDeque::from([current]);

        while queue.len() == 1 || degree(current) != 2 {
            current = *self
                .neighbours(current)
                .iter()
                .find(|&n| !pos.contains_key(n) && degree(*n) < 4)
                .unwrap();
            pos.insert(current, (queue.len() as i32, 0));
            queue.push_back(current);
        }

        while let Some(above) = queue.pop_front() {
            let (x, y) = pos[&above];
            if let Some(&n) = self
                .neighbours(above)
                .iter()
                .find(|&n| !pos.contains_key(n))
            {
                pos.insert(n, (x, y + 1));
                queue.push_back(n);
            }
        }

        pos
    }
}

fn process(input: &str) -> Result<(i32, i32)> {
    let graph: Graph = input.parse()?;
    let pos = graph.positions();

    let points = [1, 2, 3, 2026].map(|n| pos[&n]);
    for flipped in [false, true] {
        for rots in 0..4usize {
            let [(x1, y1), p2, p3, pt] =
                points.map(|p| rot90n(if flipped { flip(p) } else { p }, rots));

            let (dx, dy) = (47 - x1, 30 - y1);
            let shift = |(x, y): (i32, i32)| (x + dx, y + dy);
            if shift(p2) == (29, 59) && shift(p3) == (56, 35) {
                return Ok(shift(pt));
            }
        }
    }

    todo!()
}

fn rot90n((x, y): (i32, i32), n: usize) -> (i32, i32) {
    if n == 0 {
        (x, y)
    } else {
        rot90n((-y, x), n - 1)
    }
}

fn flip((x, y): (i32, i32)) -> (i32, i32) {
    (-x, y)
}
