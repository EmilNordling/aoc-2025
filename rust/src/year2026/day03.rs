use std::collections::HashMap;

type Point = (isize, isize);
type Input = (Vec<Point>, usize, usize);

pub fn parse(input: &str) -> Input {
    let rows = input.lines().count();
    let cols = input.lines().next().map_or(0, |line| line.len());

    let mut points = Vec::<Point>::new();
    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                points.push((col as isize, row as isize));
            }
        }
    }

    (points, rows, cols)
}

fn count_squares(input: &Input, lock_axis: bool) -> usize {
    let (points, rows, cols) = input;

    let mut buckets: HashMap<(Point, isize), Vec<(Point, Point)>> = HashMap::new();
    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            // If we want to check only squares that's not roatated
            if lock_axis && ((a.0 - b.0).abs() != (a.1 - b.1).abs()) {
                continue;
            }

            let mid = (a.0 + b.0, a.1 + b.1);
            let len2 = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
            buckets.entry((mid, len2)).or_default().push((a, b));
        }
    }

    let mut peaks = vec![vec![0; 2 * cols - 1]; 2 * rows - 1];
    for ((mid, _), pairs) in &buckets {
        for (i, &(a, b)) in pairs.iter().enumerate() {
            for &(c, d) in &pairs[i + 1..] {
                let cross_1 = (b.0 - a.0, b.1 - a.1);
                let cross_2 = (d.0 - c.0, d.1 - c.1);
                if cross_1.0 * cross_2.0 + cross_1.1 * cross_2.1 == 0 {
                    peaks[mid.0 as usize][mid.1 as usize] += 1;
                }
            }
        }
    }

    peaks.iter().flatten().sum()
}

pub fn part1(input: &Input) -> usize {
    count_squares(input, true)
}

pub fn part2(input: &Input) -> usize {
    count_squares(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let cases = [
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(part1(&parse(input)), expected);
        }
    }

    #[test]
    fn test_part2() {
        let cases = [
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "....#..
.......
#......
.......
......#
.......
..#....",
                1,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(part2(&parse(input)), expected);
        }
    }
}
