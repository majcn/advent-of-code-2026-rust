advent_of_code::solution!(3);

use advent_of_code::maneatingape::grid::*;
use advent_of_code::maneatingape::point::*;

fn parse_data(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part_one(input: &str) -> Option<u32> {
    let grid = parse_data(input);

    let mut result = 0;
    for p in grid.points() {
        if grid[p] == b'#' {
            let mut diagonal_point = p + DOWN + RIGHT;
            while grid.contains(diagonal_point) {
                if grid[diagonal_point] == b'#'
                    && grid[Point::new(p.x, diagonal_point.y)] == b'#'
                    && grid[Point::new(diagonal_point.x, p.y)] == b'#'
                {
                    result += 1;
                }

                diagonal_point += DOWN + RIGHT;
            }
        }
    }

    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let grid = parse_data(input);
    let trees = grid.points().filter(|&p| grid[p] == b'#').collect::<Vec<_>>();

    let mut result = 0;
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (p1, p2) = (trees[i], trees[j]);
            let (dx, dy) = (p2.x - p1.x, p2.y - p1.y);

            let p3 = Point::new(p1.x - dy, p1.y + dx);
            if !grid.contains(p3) || grid[p3] != b'#' {
                continue;
            }

            let p4 = Point::new(p2.x - dy, p2.y + dx);
            if !grid.contains(p4) || grid[p4] != b'#' {
                continue;
            }

            result += 1;
        }
    }
    let result = result / 2;

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_one(&input);
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_two(&input);
        assert_eq!(result, Some(196));
    }
}
