use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args);

    let contents =
        fs::read_to_string(config.file_path).expect("should have been able to read file_path");
    println!("contents {contents}")
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn new(args: &[String]) -> Config {
        if args.len() != 3 {
            panic!(
                "minigrep expects 2 arguments: minigrep <query> <file_path>. Got {}: {:?}",
                args.len(),
                args
            )
        }
        let file_path = args[2].clone();
        let query = args[1].clone();

        println!("Searching for {} in {}", query, file_path);
        Config { query, file_path }
    }
}
