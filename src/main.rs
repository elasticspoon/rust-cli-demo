use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        panic!(
            "minigrep expects 2 arguments: minigrep <query> <file_path>. Got {}: {:?}",
            args.len(),
            args
        )
    }
    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {} in {}", query, file_path)
}
