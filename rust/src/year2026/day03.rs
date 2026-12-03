type Input = Vec<Vec<char>>;

pub fn parse(input: &str) -> Input {
    input.lines().map(|line| line.chars().collect()).collect()
}

pub fn part1(input: &Input) -> usize {
    let mut count: usize = 0;

    for (row, line) in input.iter().enumerate() {
        for (col, ch) in line.iter().enumerate() {
            if *ch != '#' {
                continue;
            }

            let mut i = 1;
            while col + i < line.len() {
                if line[col + i] == '#' {
                    if row + i >= input.len() {
                        break;
                    }
                    if col + i >= line.len() {
                        break;
                    }

                    if input[row + i][col] == '#' && input[row + i][col + i] == '#' {
                        count += 1;
                    }
                }

                i += 1;
            }
        }
    }

    count
}

pub fn part2(_: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let test_input_1: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let input = parse(&test_input_1);
        assert_eq!(part1(&input), 2);

        let test_input_2: &str = "#####
#####
#####
#####
#####";
        let input = parse(&test_input_2);
        assert_eq!(part1(&input), 30);
    }
}
