use std::fs;
use std::io;
use std::time::Instant;
use std::hint::black_box;

fn main() {

    //part 1
    /* let input = read_input().unwrap();
    let mut steps = 0;
    let iterations = 10_000;
    let start = Instant::now();

    for _ in 0..iterations {
        for barcode in input.lines() {
            steps += get_barcode_pattern(barcode);
    
        }
        steps = 0;
    } */
    
    /* println!("Average time: {:?}", start.elapsed()/iterations);
    println!("Steps: {steps}"); */
    //part 2

    let input = read_input().unwrap();
    let clean_input = input.replace('\n', "");
    /* let iterations = 10_000;
    let mut steps = 0;
    let start = Instant::now();
    for _ in 0..iterations { */
        let steps = black_box(get_barcode_pattern(&clean_input));
    /* }
    println!("Average time: {:?}", start.elapsed()/iterations); */

    println!("number of steps is: {steps}");
}

fn read_input() -> Result<String, io::Error> {

    let contents = fs::read_to_string("input.txt")?;

    Ok(contents)

}

fn get_barcode_pattern(barcode: &str) -> usize {

    let length = barcode.len();
    let mut important_c: Vec<(char,usize)> = Vec::new();

    for (index, c) in barcode.chars().enumerate() {
        if c != '?' {
            important_c.push((c,index));
        }
    }

    let mut pattern_size = 1;

    'candidate: for size in 1..=length {
        let mut pattern: Vec<char> = vec!['?'; size];
        //test different modulo
        for (_, &imp_char) in important_c.iter().enumerate() {

            let test_modulo = imp_char.1 % size;

            if pattern[test_modulo] == '?' {
                pattern[test_modulo] = imp_char.0;
            } else if pattern[test_modulo] == imp_char.0 {
                continue;
            } else {
                // Reject pattern
                continue 'candidate;
            }

        }

        //valid pattern
        pattern_size = size;
        break;
    } 

    pattern_size
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn test_o__v___y() {

        let barcode = "o??v???y";

        let size = get_barcode_pattern(barcode);

        assert_eq!(size, 5);
    }

    #[test]
    fn test__bg_v__() {

        let barcode = "??bg?v??";

        let size = get_barcode_pattern(barcode);

        assert_eq!(size, 4);
    }

    #[test]
    fn test__b_____() {

        let barcode = "??b?????";

        let size = get_barcode_pattern(barcode);

        assert_eq!(size, 1);
    }

    #[test]
    fn test_part2() {
        let barcode = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        let size = get_barcode_pattern(barcode);

        assert_eq!(size, 16);
    }


}