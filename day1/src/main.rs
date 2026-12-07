use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, self, BufReader};
use std::time::Instant;
use std::hint::black_box;


fn main() {
    let mut main_list = read_input().unwrap();

    
    //main_list.sort();

  //  find_most_occurance(&main_list);

    let iterations = 10_000;
    let start = Instant::now();

    for _ in 0..iterations {
        let mut list = main_list.clone();
        list.sort();
        black_box(find_least_occurance(black_box(&list)));
    }

    
    println!("average: {:?}", start.elapsed()/iterations);
    
}

fn find_least_occurance_hash(list: &[i32]) {
    let mut occurances: HashMap<i32,i32> = HashMap::new();
    let mut least3: HashMap<i32,i32> = HashMap::new();

    for (_,num) in list.iter().enumerate() {
        *occurances.entry(*num).or_insert(0) += 1;
    }

    for (number,count) in occurances.iter() {
        if least3.len() < 3 {
            least3.insert(*number, *count);
        } else {
           // let mut most_occurance = 0;
           // let mut most_occur_idx = 0;
            
            let highest = least3.iter().max_by_key(|(_,c)| **c);

            if let Some((&key,&highest_count)) = highest {
                if *count < highest_count {
                    least3.remove(&key);
                    least3.insert(*number, *count);
                }
                
            }
        }
    }
   /*  let mut total = 1;
    for (key,value) in least3.iter() {
            print!("{}: {}, ", key, value);
            total *= *key;
    }
    println!("\nTotal: {}", total);
 */
}

fn find_least_occurance(list: &Vec<i32>) {
    let mut least3: HashMap<i32,i32> = HashMap::new();
    let mut count = 0;

    for (indx, number) in list.iter().enumerate() {

        if list.get(indx+1) == Some(number) {
            count +=1;
        } else if least3.len() < 3 {
            count += 1;
            least3.insert(*number, count);
            count = 0;
        } else {
            count += 1;
            let mut most_occurance = 0;
            let mut most_occur_idx = 0;
            
            for (key, value) in least3.iter() {
                if *value > most_occurance {
                    most_occurance = *value;
                    most_occur_idx = *key;
                }
            }

            if count < most_occurance {
                least3.remove(&most_occur_idx);
                least3.insert(*number, count);
            }
            count = 0;
        }

    }
    /* let mut total = 1;
    for (key,value) in least3.iter() {
            print!("{}: {}, ", key, value);
            total *= *key;
    }
    println!("\nTotal: {}", total); */
}

fn find_most_occurance(list: &Vec<i32>) {
    let mut top3: HashMap<i32,i32> = HashMap::new();
    let mut count = 0;
    for (indx,number) in list.iter().enumerate() {

        if list.get(indx+1) == Some(number) {
            count +=1;
        } else if top3.len() < 3{
            count+= 1;
            top3.insert(*number, count);
            count = 0;
            for (k,v) in top3.iter() {
                print!("{}: {}, ", k, v);
            }
            println!("");
        } else {
            count += 1;
            let mut least_occurance = i32::MAX;
            let mut least_occur_indx = 0;
            for (key,value) in top3.iter() {
                if *value < least_occurance {
                    least_occurance = *value;
                    least_occur_indx = *key;
                }
            }
            if count > least_occurance {
                top3.remove(&least_occur_indx);
                top3.insert(*number, count);
            }

            count = 0;
        }

    } 
    let mut total = 1;
    for (key,value) in top3.iter() {
            print!("{}: {}, ", key, value);
            total *= *key;
    }
    println!("\nTotal: {}", total);
}


fn read_input() -> io::Result<Vec<i32>>{

    let mut list:Vec<i32> = Vec::new();

    let file = File::open("input.txt")?;

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;

        let num: i32 = line.parse().unwrap();

        list.push(num);
    }

    Ok(list)

}