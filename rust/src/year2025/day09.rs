type Input<'a> = Vec<(i32, i32)>;

pub fn parse<'a>(input: &'a str) -> Input<'a> {
    input
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.trim().split(',').collect();
            let x = parts[0].parse::<i32>().unwrap();
            let y = parts[1].parse::<i32>().unwrap();
            (x, y)
        })
        .collect()
}

pub fn part1(input: &Input) -> i32 {
    let min_x = input.iter().map(|p| p.0).min().unwrap();
    let max_x = input.iter().map(|p| p.0).max().unwrap();
    let min_y = input.iter().map(|p| p.1).min().unwrap();

    let mut y_values: Vec<i32> = input.iter().map(|p| p.1).collect();
    y_values.sort_unstable();
    y_values.dedup();

    let max_y = y_values[y_values.len() - 2];

    let width = max_x - min_x + 1;
    let height = max_y - min_y + 1;

    width * height
}

pub fn part2(_input: &Input) -> i32 {
    0
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = "7,1
    11,1
    11,7
    9,7
    9,5
    2,5
    2,3
    7,3";

    #[test]
    fn test_part1() {
        let input = parse(TEST_INPUT);
        assert_eq!(part1(&input), 50);
    }
}
