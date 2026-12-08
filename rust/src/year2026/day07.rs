use std::collections::HashMap;

pub fn parse(input: &str) -> &str {
    input
}

type Point = (i64, i64);

#[derive(Debug)]
enum Instruction<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

#[derive(Debug)]
struct InstructionLocater<'a>(HashMap<&'a str, Instruction<'a>>);

impl<'a> InstructionLocater<'a> {
    fn parse(input: &'a str) -> Self {
        let nodes = input
            .lines()
            .filter_map(|line| line.trim().split_once(" is "))
            .map(|(name, rest)| (name, Instruction::parse(rest)))
            .collect();

        Self(nodes)
    }

    fn locate(&self, name: &str) -> Point {
        match self.0[name] {
            Instruction::At(point) => point,
            Instruction::From((dx, dy), source) => {
                let (x, y) = self.locate(source);

                (x + dx, y + dy)
            }
            Instruction::Between(first, second) => {
                let (ax, ay) = self.locate(first);
                let (bx, by) = self.locate(second);

                ((ax + bx) / 2, (ay + by) / 2)
            }
        }
    }
}

impl<'a> Instruction<'a> {
    fn parse(text: &'a str) -> Self {
        if let Some(point) = text.strip_prefix("at ") {
            return Instruction::At(parse_point(point));
        }

        if let Some((first, second)) = text
            .strip_prefix("between ")
            .and_then(|rest| rest.split_once(" and "))
        {
            return Instruction::Between(first, second);
        }

        let (offset, source) = text.split_once(" from ").unwrap();

        Instruction::From(parse_point(offset), source)
    }
}

fn parse_point(text: &str) -> Point {
    let (x, y) = text.split_once(',').unwrap();

    (x.parse().unwrap(), y.parse().unwrap())
}

pub fn part1(input: &str) -> String {
    let (x, y) = InstructionLocater::parse(input).locate("SHOVEL");

    format!("{x},{y}")
}

pub fn part2(_: &str) -> String {
    format!("")
}
