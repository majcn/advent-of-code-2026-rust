advent_of_code::solution!(4);

fn parse_data(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect::<Vec<_>>()
}

fn part_x(barcode: Vec<u8>) -> u32 {
    let sparse_barcode =
        barcode.into_iter().enumerate().filter(|(_, c)| *c != b'?').collect::<Vec<_>>();

    (1..)
        .find(|&instruction_size| {
            let mut data = vec![b'?'; instruction_size];
            for &(i, c) in &sparse_barcode {
                let di = i % instruction_size;
                if data[di] != b'?' && data[di] != c {
                    return false;
                }

                data[di] = c;
            }

            true
        })
        .unwrap() as u32
}

pub fn part_one(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let result = data.into_iter().map(part_x).sum();

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let data = parse_data(input);

    let result = part_x(data.concat());

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file_part("examples", DAY, 1);
        let result = part_one(&input);
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file_part("examples", DAY, 2);
        let result = part_two(&input);
        assert_eq!(result, Some(16));
    }
}
