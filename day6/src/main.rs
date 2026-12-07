use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;

fn main() {
/* 
    let instructions = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#; */

    let instructions = read_input().unwrap();

    process_graph(&instructions);

}

fn read_input() -> Result<String, io::Error> {

    let contents = fs::read_to_string("input.txt")?;

    Ok(contents)

}

fn process_graph(instructions: &str) {
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();
    
    for line in instructions.split("\n") {
        let (num, connected_nums) = process_grid_line(line);

        for i in 0..connected_nums.len() {
            graph.entry(num).or_default().insert(connected_nums[i]);
            graph.entry(connected_nums[i]).or_default().insert(num);
        } 
    }

    while graph.len() > 1 {
        let mut to_remove: Vec<u32> = Vec::new();

        for node in &graph {
           if node.1.len() < 4 {
               to_remove.push(*node.0);
           }

        }

        for num in to_remove {
           if let Some(connections) = graph.remove(&num) {
               for neighbor in connections {
                   if let Some(node) = graph.get_mut(&neighbor) {
                       node.remove(&num);
                   }
               }
           }
        }
    }
    
    for line in &graph {
        println!("{0}", line.0);
    }

}

fn process_grid_line(grid_line: &str) -> (u32, Vec<u32>) {
    let mut light = 0;
    let mut connected_lights: Vec<u32> = Vec::new();
    if let Some((x,y)) = grid_line.split_once("-") {
        light = x.parse().unwrap();

        for light in y.split(',').into_iter() {
            connected_lights.push(light.parse().unwrap());
        }

    }

    (light, connected_lights)

}

fn find_distance(graph: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, u32> {
    let mut result: HashMap<u32,u32> = HashMap::new();

    let mut next: Vec<u32> = Vec::new();

    let mut num = graph.get(&start).unwrap();

    for _ in 0..graph.len() {
        let connected = graph.get(&start).unwrap();

        for item in connected  {
            result.insert(*item, 1);
            next.push(*item);
        }

        
    } 

    

    //distance 1
    

    result
}


#[cfg(test)]
mod tests {
    use crate::process_grid_line;


    #[test]
    fn test_process_grid_line() {
        let line = "7-8";

        let result = process_grid_line(line);

        assert_eq!(result, (7,vec![8]));
    }

    #[test]
    fn test_grid_line_2() {
        let line = "6-9,8";

        let result = process_grid_line(line);

        assert_eq!(result, (6,vec![9,8]));
    }
}

