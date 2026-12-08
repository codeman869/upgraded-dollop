use anyhow;

fn main() {
    let seed = "pwbtjcvn";
    let password_start = 1344;
    let password_length = 16;
    let password = generate_password(seed,     password_start, password_length).unwrap();

    println!("Password is: {password}");
}


fn generate_password(seed: &str, password_start: usize, password_length: usize) -> Result<String,anyhow::Error> {

    let mut password: Vec<char> = Vec::new();
    let required_length = password_start + password_length - seed.len();

    //Build the vector to hold the chars of the seed. Operations will occur on this for
    // ease
    for (_,c) in seed.chars().enumerate() {
        password.push(c);
    }

    //Algorithm
    //Find N letters from the Nth letter of the start of the seed and put to end in reverse order
    let mut round = 1;
    while password.len() <= required_length {
        let mut copy_string: Vec<char> = Vec::new();

        for k in 0..round {
            let copy_char = password[k+round-1];
            copy_string.push(copy_char);
        }

        let copy_string_length = copy_string.len();
        for _ in 0..copy_string_length {
            let copy_char = copy_string.pop().ok_or_else( || anyhow::anyhow!("No char available"))?;

            password.push(copy_char);
        }
        copy_string.clear();
        round += 1;
    }

    Ok(password[password_start-1..password_start+password_length-1].iter().collect())

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_1() {
        let seed = "abcde";
        let password_start = 60;
        let password_length = 8;

        let password = generate_password(seed, password_start, password_length).unwrap();

        assert_eq!(password, "dceacbed");
    }
}