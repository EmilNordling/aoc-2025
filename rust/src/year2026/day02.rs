type Input = Vec<char>;

pub fn parse(input: &str) -> Input {
    input.trim().chars().collect()
}

pub fn part1(input: &Input) -> i32 {
    let waypoints: &str = "roygbv";

    let (_, total) = input.iter().fold((0, 0), |(prev_index, count), &ch| {
        let index = waypoints.find(ch).unwrap() as i32;
        let step = (index - prev_index - 1).rem_euclid(waypoints.len() as i32) + 1;

        (index, count + step)
    });

    total
}

pub fn part2(input: &Input) -> usize {
    input.len() * 6 - 5
}
