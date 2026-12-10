use std::collections::VecDeque;
use std::fmt;
use std::fs;
use std::io;

const NORTH: u8 = 0b0001; //1
const EAST: u8 = 0b0010; //2
const SOUTH: u8 = 0b0100; //4
const WEST: u8 = 0b1000; //8

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
enum Tile {
    Obstruction,
    Trace(u8),
    Damaged,
}

impl Tile {
    fn add_direction(&mut self, direction: u8) {
        if let Self::Trace(mask) = self {
            *mask |= direction;
        }
    }
    fn print_time(&self) -> u64 {
        match self {
            Tile::Trace(x) => {
                if *x == EAST | WEST {
                    3
                } else if *x == (NORTH | EAST)  {
                    11
                } else if *x == (NORTH | WEST) {
                    13
                } else if *x == (SOUTH | EAST) {
                    5
                } else if *x == (SOUTH | WEST)  {
                    7
                } else if *x == (NORTH | SOUTH) {
                    2
                } 
                else {
                    0
                }
            },
            _ => 0,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Damaged => write!(f, "."),
            Tile::Obstruction => write!(f, "#"),
            Tile::Trace(x) => {
                if *x == EAST | WEST {
                    write!(f, "-")
                } else if *x == (NORTH | EAST)  {
                    write!(f, "L")
                } else if *x == (NORTH | WEST) {
                    write!(f, "J")
                } else if *x == (SOUTH | EAST) {
                    write!(f, "F")
                } else if *x == (SOUTH | WEST)  {
                    write!(f, "7")
                } else if *x == (NORTH | SOUTH) {
                    write!(f, "|")
                } 
                else {
                    write!(f,"?")
                }
            },
        }
    }
}

fn main() {

    let test_grid = r#"...#..
......
F...F.
L..7..
......
...#.."#;

    let input = read_input().unwrap();

    let mut pcb = process_grid(&input);

    repair_board(&mut pcb);

    let total = calculate_print_time(&pcb);

    //print_board(&pcb);

    println!("Total print time is: {total}");
    
}

fn repair_board(pcb: &mut Vec<Vec<Tile>>) {

    let mut pending: VecDeque<(usize, usize)> = VecDeque::new();

    for (y, row )in pcb.iter().enumerate() {
        for (x, column) in row.iter().enumerate() {
            if *column == Tile::Damaged {
                pending.push_back((x,y));
            }
        }
    }

    while let Some((x,y)) = pending.pop_front() {
        //evaluate neighbors

        let mut neighbors : Vec<Option<Tile>> = Vec::new();

        //check bounds
        if y == 0 {
            neighbors.push(None);
        } else {
            neighbors.push(Some(pcb[y-1][x]));
        }

        if x + 1 >= pcb[y].len() {
            neighbors.push(None);
        } else {
            neighbors.push(Some(pcb[y][x+1]));
        }

        if y+1 >= pcb.len() {
            neighbors.push(None)
        } else {
            neighbors.push(Some(pcb[y+1][x]));
        }

        if x == 0 {
            neighbors.push(None);
        } else {
            neighbors.push(Some(pcb[y][x-1]));
        }

        if evaluate_neighbors(&mut pcb[y][x], neighbors) {
            if y != 0 {
                pending.push_back((x,y-1));
            }
            if x+1 < pcb[0].len() {
                pending.push_back((x+1,y));
            }

            if y+1 < pcb.len() {
                pending.push_back((x,y+1));
            }
            
            if x != 0 {
                pending.push_back((x-1,y));
            }
               
        }


        //enqueue affected neighbors if resolved
    }

}

fn calculate_print_time(pcb: &Vec<Vec<Tile>>) -> u64 {
    let mut total: u64 = 0;
    for (y, row) in pcb.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let factor = (1000*x+y+1) as u64;
            total += tile.print_time() * factor;
            
        }
   }

  total
}

fn print_board(pcb: &Vec<Vec<Tile>>) {
    for (y,row) in pcb.iter().enumerate() {
        for (x,tile) in row.iter().enumerate() {
            print!("{tile}");
        }
        print!("\n");
    }
}

fn read_input() -> Result<String, io::Error> {

    let contents = fs::read_to_string("input.txt")?;

    Ok(contents)

}

fn process_grid(grid: &str) -> Vec<Vec<Tile>> {

    grid.lines().map(|line| {
        line.chars()
            .map(|c| match c {
                '.' => Tile::Damaged,
                '#' => Tile::Obstruction,
                'F' => Tile::Trace(EAST | SOUTH),
                '7' => Tile::Trace(WEST | SOUTH),
                'L' => Tile::Trace(NORTH | EAST),
                'J' => Tile::Trace(NORTH | WEST),
                '-' => Tile::Trace(EAST | WEST),
                '|' => Tile::Trace(NORTH | SOUTH),
                _ => panic!("Invalid grid, found char: {c}"),
            }).collect()
        }).collect()
}


fn evaluate_neighbors(main: &mut Tile, neighbors: Vec<Option<Tile>>) -> bool  {
    //Neighbors will be a vec of optional tiles, starting top at index 0 and continuing clockwise
    // with the left neighbor being at index 3. Optionals are used so that boundaries are taken into
    // account
    
    // Guard statement, cannot modify an obstruction
    if *main != Tile::Damaged {
        return false;
    }
    //let mut return_tile = main.clone();
    let mut available_connections: u8 = 0;
    let mut required_connections: u8 = 0;
    //Look at all the neighbors
    for (index, neighbor) in neighbors.iter().enumerate() {

        if neighbor.is_none() || neighbor.unwrap() == Tile::Obstruction {
            //Edge case / Obstruction 
            continue;
        }

       if let Some(x) = neighbor {
            match x {
                Tile::Damaged => available_connections |= add_possible_connection(index),
                Tile::Trace(dir) => {
                    if index == 0 && dir & SOUTH != 0 {
                        required_connections |= NORTH;
                        available_connections |= NORTH;
                    } else if index == 1 && dir & WEST != 0 {
                        required_connections |= EAST;
                        available_connections |= EAST;
                    } else if index == 2 && dir & NORTH != 0 {
                        required_connections |= SOUTH;
                        available_connections |= SOUTH; 
                    } else if index == 3 && dir & EAST != 0 {
                        required_connections |= WEST;
                        available_connections |= WEST;
                    }

                }, 
                _ => (),
            }
       }

    }

    if required_connections.count_ones() == 2 {
        *main = Tile::Trace(required_connections);
        return true;
    } else if available_connections.count_ones() == 2 {
        *main = Tile::Trace(available_connections);
        return true;
    }

    false

    //*main = Tile::Trace(available_connections);

}

fn add_possible_connection(index: usize) -> u8 {
    if index == 0 {
        NORTH
    } else if index == 1 {
        EAST        
    } else if index == 2 {
        SOUTH
    } else {
        WEST
    }
}

/* fn add_possible_trace(trace_direction: u8) -> u8 {
    if trace_direction == NORTH {
        SOUTH
    } else if trace_direction == EAST {
       WEST
    } else if trace_direction == SOUTH {
        NORTH
    } else {
        EAST
    } 
}
    */


#[cfg(test)]
mod tests {

use super::*;

    #[test]
    fn test_upper_left_corner() {

        let mut main: Tile = Tile::Damaged;

        let neighbors:Vec<Option<Tile>> = vec![None, Some(Tile::Damaged), Some(Tile::Damaged), None];

        evaluate_neighbors(&mut main, neighbors);

        assert_eq!(main, Tile::Trace(EAST | SOUTH));

    }

    #[test]
    fn test_upper_tile_east_obs() {
        let mut main: Tile = Tile::Damaged;

        let neighbors:Vec<Option<Tile>> = vec![None, Some(Tile::Obstruction), Some(Tile::Damaged), Some(Tile::Damaged)];

        evaluate_neighbors(&mut main, neighbors);

        assert_eq!(main, Tile::Trace(WEST | SOUTH));
    }

    #[test]
    fn test_upper_tile_east_west() {
        let mut main: Tile = Tile::Damaged;

        let neighbors:Vec<Option<Tile>> = vec![None, Some(Tile::Trace(WEST | SOUTH)), Some(Tile::Damaged), Some(Tile::Trace(EAST | SOUTH))];

        evaluate_neighbors(&mut main, neighbors);

        assert_eq!(main, Tile::Trace(WEST | EAST));
    }

    #[test]
    fn test_process_grid() {
        let grid = r#"...#..
......
F...F.
L..7..
......
...#.."#;

        let pcb = process_grid(grid);

        let expected = vec![
        vec![Tile::Damaged, Tile::Damaged, Tile::Damaged,Tile::Obstruction, Tile::Damaged, Tile::Damaged,],
        vec![Tile::Damaged;6],
        vec![Tile::Trace(EAST | SOUTH), Tile::Damaged, Tile::Damaged, Tile::Damaged,Tile::Trace(EAST | SOUTH),Tile::Damaged],
        vec![Tile::Trace(NORTH | EAST), Tile::Damaged, Tile::Damaged, Tile::Trace(WEST | SOUTH), Tile::Damaged, Tile::Damaged,],
        vec![Tile::Damaged;6],
        vec![Tile::Damaged, Tile::Damaged,Tile::Damaged,Tile::Obstruction, Tile::Damaged, Tile::Damaged,],
        ];

        assert_eq!(pcb, expected);
    }
}

