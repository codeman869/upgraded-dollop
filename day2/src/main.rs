use std::fs;
use std::io;
use std::time::Instant;
use std::hint::black_box;

fn main() {
    //et path = String::from("roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv");
    //let program = String::from("roygbv");

    let program = read_input().unwrap();
    let program = program.trim();

    let distance = longest_path(program);

    println!("Distance: {distance}");

    //let iterations = 10_000;
    //let start = Instant::now();
/* 
    for _ in 0..iterations {
        black_box(traverse_path(black_box(&program)));
    }

    
    pr intln!("average: {:?}", start.elapsed()/iterations);
*/
    //let distance = traverse_path(&program);

    //println!("Distance traveled is: {distance}");
}

fn longest_path(program: &str) -> usize {
    // r -> r
    // r -> v
    // r -> b
    // r -> g
    // r -> y
    // r -> o
    /* 
    let num_r = program.chars().filter(|c| *c == 'r').count();
    let num_v = program.chars().filter(|c| *c == 'v').count();
 */
    let mut counts :[usize; 6] = [0;6];

    for (_, c) in program.chars().enumerate() {
        match c {
            'r' => counts[0] += 1,
            'v' => counts[1] += 1,
            'b' => counts[2] += 1,
            'g' => counts[3] += 1,
            'y' => counts[4] += 1,
            'o' => counts[5] += 1,
            _ => continue
        }

        
    }

    // For total revolutions
/*     for num in counts {
        println!("{num}");
        let multiplier = if num == 0 { 0 } else { num - 1 };
        total += 6*multiplier;
    } */

    //let length = counts.len();
    let mut previous_index = 0;
    let mut total = 0;

    for (index, &count) in counts.iter().enumerate() {
        if count == 0 {
            continue;
        }

        total += 6 - (index - previous_index);

        total += 6 * (count - 1);

        previous_index = index;

    } 

    total


}

fn traverse_path(program: &str) -> i32 {

    //let program_ptr = program.as_ptr();
    let mut distance = 0;
    let mut program_counter = 0;

    let path = "roygbv".to_string();
    let path_length = path.len();
    let program_length = program.len();
    let mut index = 0;
    while program_counter < program_length {
        let rem = index % path_length;
        //println!("Checking path of {rem}");
        let path_char = path.chars().nth(rem).unwrap();
        if index == 0 { 
            //Base case - robot starts here
            //println!("Robot starts on {path_char}");
            //distance+=1;
            index += 1;
            continue;
        }
        //println!("testing {path_char}");
        
        
        if let Some(program_char) = program.chars().nth(program_counter) 
            && program_char == path_char {
            // This is where we need to update the program counter to the next position
            program_counter += 1;
            distance += 1;
            index += 1;
            //println!("Found a match in program at {path_char}");

        } else if let Some(_) = program.chars().nth(program_counter) {
            //Program not done, moving to next step in the path;
            //Move to next char
            distance += 1;
            index += 1;
            //println!("Increasing distance, distance now: {distance}");
        } else {
            //End of program
            break;
        }
        //println!("Moving to next path char");
    }

    distance
}

fn read_input() -> Result<String, io::Error> {

    let contents = fs::read_to_string("input.txt")?;

    Ok(contents)

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roygbv() {

        let program = String::from("roygbv");

        let distance = traverse_path(&program);

        assert_eq!(distance,11);

    }

    #[test]
    fn test_vbgyor() {

        let program = String::from("vbgyor");

        let distance = traverse_path(&program);

        assert_eq!(distance,30);
    }

    #[test]
    fn test_vvvvvv() {
        
        let program = String::from("vvvvvv");

        let distance = traverse_path(&program);

        assert_eq!(distance,35);
    }

    #[test]
    fn test_longest_rybryb() {

        let program = &"rybryb".to_string();

        let distance = longest_path(&program);

        assert_eq!(distance,32);
    }

    #[test]
    fn test_longest_vrvbvg() {

        let program = &"vrvbvg".to_string();

        let distance = longest_path(&program);

        assert_eq!(distance,33);
    }

     #[test]
    fn test_longest_groovyyoyo() {

        let program = &"groovyyoyo".to_string();

        let distance = longest_path(&program);

        assert_eq!(distance,55);
    }

    #[test]
    fn test_longest_roygbvroygbvroygbv() {

        let program = &"roygbvroygbvroygbv".to_string();

        let distance = longest_path(&program);

        assert_eq!(distance,103);
    }
}