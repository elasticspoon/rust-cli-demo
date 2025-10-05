use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        panic!(
            "minigrep expects 2 arguments: minigrep <query> <file_path>. Got {}: {:?}",
            args.len(),
            args
        )
    }
    let file_path = &args[2];
    let query = &args[1];
    println!("Searching for {} in {}", query, file_path);

    let contents = fs::read_to_string(file_path).expect("should have been able to read file_path");
    println!("contents {contents}")
}
