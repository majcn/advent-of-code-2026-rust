advent_of_code::solution!(5);

use advent_of_code::maneatingape::hash::*;

fn parse_data(input: &str) -> Vec<Button> {
    let mut result = vec![];

    #[inline]
    fn byte_to_u32(b: u8) -> u32 {
        (b - b'0') as u32
    }

    for op_str in input.split_ascii_whitespace() {
        let op_bytes = op_str.as_bytes();
        if op_bytes[2] == b'-' {
            let from = byte_to_u32(op_bytes[1]);
            let to = byte_to_u32(op_bytes[4]);
            result.push(Button::Replace(from, to));
        } else {
            result.push(match op_bytes[1] {
                b'0'..=b'9' => Button::Append(byte_to_u32(op_bytes[1])),
                b'*' => Button::Multiply(byte_to_u32(op_bytes[2])),
                b'/' => Button::Divide(byte_to_u32(op_bytes[2])),
                b'o' => Button::Oct,
                b'b' => Button::Bksp,
                _ => unreachable!(),
            });
        }
    }

    result
}

enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, n: u32) -> u32 {
        match self {
            &Button::Append(x) => n * 10 + x,
            &Button::Multiply(x) => n * x,
            &Button::Divide(x) => n / x,
            &Button::Replace(from, to) => {
                if n == 0 && from == 0 {
                    return to;
                }

                let mut n = n;
                let mut result = 0;
                let mut place = 1;

                while n > 0 {
                    let digit = n % 10;
                    result += if digit == from { to } else { digit } * place;
                    n /= 10;
                    place *= 10;
                }

                result
            }
            Button::Bksp => n / 10,
            Button::Oct => {
                let mut n = n;
                let mut result = 0;
                let mut place = 1;

                while n > 0 {
                    result += (n % 8) * place;
                    n /= 8;
                    place *= 10;
                }

                result
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let buttons = parse_data(input);

    let mut results = FastSet::new();
    let mut cache = FastSet::new();
    let mut queue = vec![(0, 0u8)];

    while let Some((display, presses)) = queue.pop() {
        let next_presses = presses + 1;

        for button in &buttons {
            let next_display = button.press(display);
            results.insert(next_display);

            if (next_presses == 1 || next_presses == 2)
                && cache.insert((next_display, next_presses))
            {
                queue.push((next_display, next_presses));
            }
        }
    }

    let result = results.iter().sum();

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let buttons = parse_data(input);

    let mut results = FastSet::new();
    let mut queue = vec![0];

    while let Some(display) = queue.pop() {
        for button in &buttons {
            let next_display = button.press(display);

            if next_display < 10000 && results.insert(next_display) {
                queue.push(next_display);
            }
        }
    }

    let result = results.iter().sum();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_one(&input);
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_two(&input);
        assert_eq!(result, Some(35332647));
    }
}
