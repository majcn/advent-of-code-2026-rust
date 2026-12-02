advent_of_code::solution!(1);

use advent_of_code::maneatingape::parse::*;

fn parse_data(input: &str) -> Vec<usize> {
    input.iter_unsigned().collect()
}

struct Id {
    location: usize,
    count: usize,
}

const N: usize = 1000;
fn part_x<K, F>(data: Vec<usize>, sort_function: F) -> usize
where
    F: Fn(&Id) -> K,
    K: std::cmp::Ord,
{
    let mut result: [Id; N] = std::array::from_fn(|i| Id { location: i, count: 0 });
    for n in data {
        result[n].count += 1;
    }

    result
        .select_nth_unstable_by_key(3, sort_function)
        .0
        .iter()
        .fold(1, |acc, id| acc * id.location)
}

pub fn part_one(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let result = part_x(data, |id| std::cmp::Reverse(id.count)) as u32;

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let result = part_x(data, |id| id.count.wrapping_sub(1)) as u32;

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
