use std::{env, fs::read_to_string};

fn main() {
    let args: Vec<String> = env::args().collect();

    let answer = read_to_string(&args[1])
        .unwrap()
        .trim()
        .split(",")
        .fold(0u128, |acc, curr| {
            let mut iter = curr.split("-");
            let min = iter.next().unwrap();
            let max = iter.next().unwrap();

            let digits = min.len() as u32;
            let min = min.parse::<u128>().unwrap();
            let max = max.parse::<u128>().unwrap();

            let mut sum: u128 = 0;

            // prefix can be at most digits/2 digits long
            for exp in 0..(digits / 2) {
                if digits.is_multiple_of(exp + 1) {
                    continue; 
                }
                let prefix_repeat = digits / (exp + 1);
                let i = 10u128.pow(exp);
                let j = 10u128.pow(exp + 1) - 1;
                for prefix in i..=j {
                    let invalid = (0..prefix_repeat)
                        .fold(prefix, |acc, _| acc * 10u128.pow(exp + 1) + prefix);
                    println!("invalid id: {invalid}");
                    if invalid < min {
                        continue;
                    }
                    if invalid > max {
                        break;
                    }
                    sum += invalid
                }
            }

            sum + acc
        });

    println!("answer: {}", answer);
}
