use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    let contents =
        fs::read_to_string(config.file_path).expect("should have been able to read file_path");
    println!("contents {contents}")
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, String> {
        if args.len() != 3 {
            return Err(format!(
                "minigrep expects 2 arguments: minigrep <query> <file_path>. Got {}: {:?}",
                args.len(),
                args
            ));
        }
        let file_path = args[2].clone();
        let query = args[1].clone();

        println!("Searching for {} in {}", query, file_path);
        Ok(Config { query, file_path })
    }
}
