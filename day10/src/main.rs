use std::collections::VecDeque;
use std::fs;
use std::io;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Tile {
    Crystal,
    Path,
    Shelter,
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Crystal,
            '.' => Self::Path,
            'S' => Self::Shelter,
            _ => panic!("Invalid character: {value}"),
        }
    }
}

struct Region {
    grid: Vec<Vec<Tile>>,
    robots: Vec<(usize, usize)>,
}

fn main() {
    let input = read_input().unwrap();

    let regions = parse_regions(&input);

    let distance = solve_regions(&regions).unwrap();

    println!("Total distance is: {distance}");
}

fn parse_regions(input: &str) -> Vec<Region> {
    input.trim().split("\n\n").map(parse_grid).collect()
}

fn parse_grid(input: &str) -> Region {
    let mut grid = Vec::new();
    let mut robots = Vec::new();

    for (y, line) in input.lines().enumerate() {
        let mut row = Vec::new();

        for (x, c) in line.chars().enumerate() {
            let tile = match c {
                '@' => {
                    //println!("Robot found at {x}, {y}");
                    robots.push((x, y));
                    Tile::Path
                }
                _ => Tile::from(c),
            };
            row.push(tile);
        }
        grid.push(row);
    }

    Region { grid, robots }
}

fn solve_regions(regions: &[Region]) -> Option<usize> {
    regions.iter().map(solve_region).product()
}

fn solve_region(region: &Region) -> Option<usize> {
    region.robots.iter().map(|&robot| bfs(region, robot)).sum()
}

fn bfs(region: &Region, start: (usize, usize)) -> Option<usize> {
    let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
    let mut visited: Vec<(usize, usize)> = Vec::new();

    queue.push_back((start.0, start.1, 0));
    visited.push((start.0, start.1));

    while let Some((x, y, distance)) = queue.pop_front() {
        //process tile
        if region.grid[y][x] == Tile::Shelter {
            //Found the stopping point
            return Some(distance);
        }

        // Look at each neighbor add to queue if not visited
        if y != 0 && region.grid[y - 1][x] != Tile::Crystal && !visited.contains(&(x, y - 1)) {
            queue.push_back((x, y - 1, distance + 1));
            visited.push((x, y - 1));
        }

        if x + 1 < region.grid[0].len()
            && region.grid[y][x + 1] != Tile::Crystal
            && !visited.contains(&(x + 1, y))
        {
            queue.push_back((x + 1, y, distance + 1));
            visited.push((x + 1, y));
        }

        if y + 1 < region.grid.len()
            && region.grid[y + 1][x] != Tile::Crystal
            && !visited.contains(&(x, y + 1))
        {
            queue.push_back((x, y + 1, distance + 1));
            visited.push((x, y + 1));
        }

        if x != 0 && region.grid[y][x - 1] != Tile::Crystal && !visited.contains(&(x - 1, y)) {
            queue.push_back((x - 1, y, distance + 1));
            visited.push((x - 1, y));
        }
    }

    None
}

fn read_input() -> Result<String, io::Error> {
    let contents = fs::read_to_string("input.txt")?;

    Ok(contents)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_grid_one() {
        let input = r#"#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################"#;

        let region = parse_grid(input);

        let distance = solve_region(&region).unwrap();

        assert_eq!(distance, 36);
    }

    #[test]
    fn test_grid_two() {
        let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"#;

        let region = parse_grid(input);

        let distance = solve_region(&region).unwrap();

        assert_eq!(distance, 28);
    }

    #[test]
    fn test_grid_three() {
        let input = r#"#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

        let region = parse_grid(input);

        let distance = solve_region(&region).unwrap();

        assert_eq!(distance, 48);
    }

    #[test]
    fn test_all_regions() {
        let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

        let regions = parse_regions(input);

        let total = solve_regions(&regions).unwrap();

        assert_eq!(total, 48384);
    }
}
