advent_of_code::solution!(2);

const COST_MAP: [[u32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn parse_data(input: &str) -> Vec<usize> {
    input
        .bytes()
        .map(|c| match c {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        })
        .collect::<Vec<_>>()
}

fn part_x(program: Vec<usize>) -> u32 {
    let mut curr = 0;
    let mut result = 0;
    for next in program {
        result += COST_MAP[curr][next];
        curr = next;
    }

    result
}

pub fn part_one(input: &str) -> Option<u32> {
    let program = parse_data(input);

    let result = part_x(program);

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut program = parse_data(input);
    program.sort_unstable_by_key(|&x| if x == 0 { 0 } else { usize::MAX - x });

    let result = part_x(program);

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_one(&input);
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_two(&input);
        assert_eq!(result, Some(31));
    }
}
