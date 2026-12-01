advent_of_code::solution!(1);

use advent_of_code::maneatingape::parse::*;

fn parse_data(input: &str) -> Vec<u32> {
    input.iter_unsigned().collect()
}

const N: usize = 1000;
fn part_x(data: Vec<u32>) -> [[usize; 2]; N] {
    let mut result = [[0, 0]; N];

    for (i, item) in result.iter_mut().enumerate() {
        item[0] = i;
    }

    for n in data {
        result[n as usize][1] += 1;
    }

    result.sort_unstable_by(|[_, a], [_, b]| b.cmp(a));

    result
}

pub fn part_one(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let least_common_3 = part_x(data).into_iter().take(3);
    let result = least_common_3.fold(1, |acc, [i, _]| acc * i) as u32;

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let most_common_3 = part_x(data).into_iter().rev().filter(|[_, c]| *c > 0).take(3);
    let result = most_common_3.fold(1, |acc, [i, _]| acc * i) as u32;

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_one(&input);
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_two(&input);
        assert_eq!(result, Some(193050));
    }
}
