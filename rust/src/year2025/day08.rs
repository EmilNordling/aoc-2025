type Input<'a> = Vec<Point3D>;

pub fn parse<'a>(input: &'a str) -> Input<'a> {
    input
        .lines()
        .map(|line| {
            let coords: Vec<i32> = line.split(',').map(|s| s.parse().unwrap()).collect();
            Point3D {
                x: coords[0],
                y: coords[1],
                z: coords[2],
            }
        })
        .collect()
}

pub fn part1(input: &Input) -> i32 {
    let n = input.len();

    let mut edges = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let dist_sq = input[i].squared_distance(&input[j]);
            edges.push((dist_sq, i, j));
        }
    }

    edges.sort_by_key(|e| e.0);

    let mut uf = UnionFind::new(n);

    let num_connections = n / 2;

    for (_, i, j) in edges.iter().take(num_connections) {
        uf.union(*i, *j);
    }

    let mut sizes = uf.get_circuit_sizes();
    sizes.sort_by(|a, b| b.cmp(a));

    (sizes[0] * sizes[1] * sizes[2]) as i32
}

pub fn part2<'a>(_input: &Input) -> &'a str {
    "0"
}

#[derive(Debug, Clone, Copy)]
pub struct Point3D {
    x: i32,
    y: i32,
    z: i32,
}

impl Point3D {
    fn squared_distance(&self, other: &Point3D) -> i64 {
        let dx = (self.x - other.x) as i64;
        let dy = (self.y - other.y) as i64;
        let dz = (self.z - other.z) as i64;
        dx * dx + dy * dy + dz * dz
    }
}

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, x: usize, y: usize) -> bool {
        let root_x = self.find(x);
        let root_y = self.find(y);

        if root_x == root_y {
            return false;
        }

        if self.size[root_x] < self.size[root_y] {
            self.parent[root_x] = root_y;
            self.size[root_y] += self.size[root_x];
        } else {
            self.parent[root_y] = root_x;
            self.size[root_x] += self.size[root_y];
        }
        true
    }

    fn get_circuit_sizes(&mut self) -> Vec<usize> {
        let mut sizes = Vec::new();
        let n = self.parent.len();

        for i in 0..n {
            if self.find(i) == i {
                sizes.push(self.size[i]);
            }
        }
        sizes
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

    #[test]
    #[ignore]
    fn test_part1() {
        let input = parse(TEST_INPUT);
        assert_eq!(part1(&input), 40);
    }
}
