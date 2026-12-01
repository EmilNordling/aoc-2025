use std::collections::HashMap;

type Input = Vec<i32>;

pub fn parse(input: &str) -> Input {
    input
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

pub fn part1(input: &Input) -> i32 {
    let m = input
        .into_iter()
        .fold(HashMap::<i32, i32>::new(), |mut m, v| {
            *m.entry(*v).or_insert(0) += 1;
            m
        });

    let mut x: Vec<_> = m.iter().collect();
    x.sort_by(|a, b| b.1.cmp(a.1));

    x[0].0 * x[1].0 * x[2].0
}

pub fn part2(input: &Input) -> i32 {
    let m = input
        .into_iter()
        .fold(HashMap::<i32, i32>::new(), |mut m, v| {
            *m.entry(*v).or_insert(0) += 1;
            m
        });

    let mut x: Vec<_> = m.iter().collect();
    x.sort_by(|a, b| a.1.cmp(b.1));

    x[0].0 * x[1].0 * x[2].0
}
