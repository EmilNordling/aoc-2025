type Input = Lexer;

#[derive(Debug, Clone)]
enum Instruction {
    Number(usize),
    Multiply,
    Divide,
}

#[derive(Debug, Clone)]
pub struct Lexer {
    instructions: Vec<Instruction>,
}

impl Lexer {
    fn new(instructions: Vec<Instruction>) -> Self {
        Self { instructions }
    }

    fn parse(&self, instructions: Vec<&str>) -> () {}
}

pub fn parse(input: &str) -> Input {
    let instructions: Vec<&str> = input.trim().split(' ').collect();

    let lexer = Lexer::new(vec![]);

    lexer.parse(instructions);

    // [9] [3] [0->4] [/3] [*6] [bksp] [*9] [oct] [1->9]
    // 93

    // [9] [*9] [/2] [1->9] [oct] [bksp]
    //
    // 0: (no buttons pushed)
    // 1:   [9][oct][bksp]
    // 2:   [9][/2][/2]
    // 4:   [9][/2]
    // 5:   [9][oct][/2]
    // 8:   [9][*9][bksp]
    // 9:   [9]
    // 11:  [9][oct]
    // 13:  [9][oct][oct]
    // 36:  [9][/2][*9]
    // 40:  [9][*9][/2]
    // 49:  [9][9][/2]
    // 81:  [9][*9]
    // 89:  [9][*9][1->9]
    // 99:  [9][9]
    // 119: [9][oct][9]
    // 121: [9][*9][oct]
    // 143: [9][9][oct]
    // 729: [9][*9][*9]
    // 819: [9][*9][9]
    // 891: [9][9][*9]
    // 999: [9][9][9]

    lexer
}

// [A]
// 0 -> A(3) -> 3 -> 3
//
// [*A]

pub fn part1(input: &Input) -> usize {
    0
}

pub fn part2(_: &Input) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268);
    }
}
