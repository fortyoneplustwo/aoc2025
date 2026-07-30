use std::{env::args, fs::read_to_string, process};

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() != 2 {
        process::exit(1);
    }

    let path = &args[1];
    let answer = read_to_string(path)
        .unwrap()
        .trim()
        .split(",")
        .fold(0u128, |acc, curr| {
            let bounds: Vec<&str> = curr.split("-").collect();
            let (min, max) = (bounds[0], bounds[1]);

            // is range within equally sized odd-numbered digits?
            if min.len() == max.len() && min.len() % 2 != 0 {
                return acc;
            }

            let mut digits = min.len() as u32;
            let mut min = min.parse::<u128>().unwrap();
            let max = max.parse().unwrap();

            // skip the entire range with an odd number of digits
            if !digits.is_multiple_of(2) {
                min = 10u128.pow(digits);
                digits += 1;
            }

            // now can assume that start has an even num of digits
            let mut d = digits / 2;
            let mut prefix = min / (10u128.pow(d)); // first half
            let max_prefix = (10u128.pow(d)) - 1; // max with half the num of digits

            let mut sum: u128 = 0;

            loop {
                let curr_invalid = prefix + (prefix * 10u128.pow(d));

                if curr_invalid < min {
                    prefix += 1
                } else if curr_invalid > max {
                    break;
                } else if prefix == max_prefix {
                    if curr_invalid <= max {
                        sum += curr_invalid;
                    }
                    // set prefix to start at the next lowest possible value
                    prefix = 10u128.pow(d + 1);
                    // skip over the next range with an odd number of digits
                    d += 2;
                } else {
                    sum += curr_invalid;
                    prefix += 1;
                }
            }

            sum + acc
        });

    println!("answer: {}", answer);
}
