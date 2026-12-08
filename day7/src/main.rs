use std::collections::HashMap;
use std::fs;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, )]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn parse(s: &str) -> Self {
        let (x,y) = s.split_once(",").unwrap();
        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }

    fn translate(self: Self, p: Self) -> Point {

        Point{ x: self.x + p.x, y: self.y + p.y}

    }

    fn between(self: Self, p: Point) -> Point {

        Point { x: ( self.x + p.x ) / 2, y: ( self.y + p.y ) / 2 }

    }
}

enum Instruction {
    Absolute(Point),
    Relative {
        reference: String,
        offset: Point,
    },
    Between {
        first: String,
        second: String,
    }
}

fn main() {

    let mut locations: HashMap<String, Point> = HashMap::new();
    let mut instructions: HashMap<String, Instruction> = HashMap::new();

    let instructions_text = read_input("input.txt").unwrap();

    //Build Instruction HashMap
    for line in instructions_text.lines() {
        let (name, instruction) = parse_instruction(line);
        instructions.insert(name.to_string(), instruction);

    }

    //let point_to_find = "SHOVEL";

    let shovel = resolve("SHOVEL", &instructions, &mut locations);

    println!("Shovel is at {0}, {1}", shovel.x, shovel.y);
    println!("Resolved: {0} Points", locations.len());

}

fn resolve(name: &str, instructions: &HashMap<String, Instruction>, resolved: &mut HashMap<String, Point>) -> Point {

    // Check if point is already resolved:
    if let Some(point) = resolved.get(name) {
        return *point;
    }
    
    // Grab instruction
    let instruction = instructions.get(name).unwrap();
    
    match instruction {
        Instruction::Absolute(x) => {
            resolved.insert(name.to_string(), *x);
            return *x;
        },
        Instruction::Between { first, second } => {
            //Calculate & Resolve
            let first_point = resolve(first, &instructions, resolved);
            let second_point = resolve(second, &instructions, resolved);

            let new_point = first_point.between(second_point);

            resolved.insert(name.to_string(), new_point);
            return new_point;
            
        },
        Instruction::Relative { reference, offset} => {
            //Calculate & Resolve
            let ref_point = resolve(reference, &instructions, resolved);
            let new_point = ref_point.translate(*offset);
            resolved.insert(name.to_string(), new_point);
            return new_point;
        }
    }
}

fn parse_instruction(instruction: &str) -> (&str, Instruction){

    let parts: Vec<&str> = instruction.split_whitespace().collect();

    //let mut result_instruction: Instruction;

    let point_name = parts[0];
    let result_instruction: Instruction = if parts[2] == "at" {
        //Absolute point instruction - extract the points from the final string
        Instruction::Absolute(Point::parse(parts[3]))
    } else if parts[2] == "between" {
        //Between instruction
        Instruction::Between { first: parts[3].to_string(), second: parts[5].to_string() }
    } else {
        //Relative Instruction
        Instruction::Relative { reference: parts[4].to_string(), offset: Point::parse(parts[2])}
    };

    (point_name, result_instruction)
}

fn read_input(filename: &str) -> Result<String, io::Error> {
    let contents = fs::read_to_string(filename)?;

    Ok(contents)
}


