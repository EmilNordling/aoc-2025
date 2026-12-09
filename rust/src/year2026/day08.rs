type Input = (String, usize, usize);

pub fn parse(input: &str) -> Input {
    let mut seed = None;
    let mut pw_start = None;
    let mut pw_length = None;

    for line in input.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Seed" => seed = Some(value.to_string()),
            "Password start" => pw_start = value.parse().ok(),
            "Password length" => pw_length = value.parse().ok(),
            _ => {}
        }
    }

    (seed.unwrap(), pw_start.unwrap(), pw_length.unwrap())
}

pub fn part1((seed, pw_start, pw_length): &Input) -> String {
    let mut seed: Vec<char> = seed.chars().collect();
    let mut i = 0;
    while seed.len() < pw_start + pw_length {
        let len = seed.len();
        seed.extend_from_within(i..i + i + 1);
        seed[len..].reverse();
        i += 1;
    }

    seed.get(pw_start - 1..pw_start - 1 + pw_length)
        .unwrap()
        .into_iter()
        .collect()
}

pub fn part2(_: &Input) -> String {
    format!("")
}
