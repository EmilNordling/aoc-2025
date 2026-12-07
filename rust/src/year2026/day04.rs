pub fn parse(input: &str) -> &str {
    input
}

fn shortest_sequence(input: Vec<char>) -> usize {
    let mut window_size = 0;
    let l = input.len();

    loop {
        window_size += 1;
        if window_size > l {
            return l;
        }

        let expected = &mut input.clone()[..window_size];
        let mut err = false;

        'outer: for chunk in input.chunks(window_size) {
            let mut row = chunk.to_vec();
            row.resize(window_size, '?');

            for (i, ch) in row.iter().enumerate() {
                if *ch == '?' {
                    continue;
                }
                if expected[i] == '?' {
                    expected[i] = *ch;
                    continue;
                }
                if expected[i] == *ch {
                    continue;
                }

                err = true;

                break 'outer;
            }
        }

        if !err {
            return window_size;
        }
    }
}

pub fn part1(raw: &str) -> usize {
    let mut sum = 0;

    let input: Vec<Vec<char>> = raw.lines().map(|l| l.trim().chars().collect()).collect();

    for x in input.iter() {
        sum += shortest_sequence(x.clone());
    }

    sum
}

pub fn part2(input: &str) -> usize {
    let input: Vec<char> = input.replace('\n', "").trim().chars().collect();

    shortest_sequence(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let cases = [
            ("o??v???y", 4),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (input, expected) in cases {
            assert_eq!(part1(&parse(input)), expected);
        }
    }
}
