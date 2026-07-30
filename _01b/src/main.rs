use std::{env, fs::read_to_string, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        process::exit(1);
    }

    let mut curr: i32 = 50;
    let mut zero_count: i32 = 0;

    read_to_string(&args[1]).unwrap().lines().for_each(|line| {
        let chars: Vec<String> = line.chars().map(|c| c.to_string()).collect();

        let dir: i32 = if chars[0] == "R" { 1 } else { -1 };
        let amount: u32 = chars[1..].concat().parse().unwrap();

        // need to know how many times we pass 0
        // i.e. how many revolutions we can make
        zero_count += (amount as i32) / 100;

        // we are now guaranteed to be back at curr
        // find out if there are any remaining steps left
        let remaining: i32 = (amount as i32) % 100;

        // no remaining steps, can return
        if remaining == 0 {
            return;
        }

        // otherwise rotate one step at a time
        for _ in 0..remaining {
            curr = (curr + dir + 100) % 100;
            if curr == 0 {
                zero_count += 1;
            }
        }

    });

    println!("answer: {}", zero_count);
}
