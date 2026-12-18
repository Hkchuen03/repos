use std::env;
use std::process;
use minigrep::Config;

fn main() {
    //let args: Vec<String> = env::args().collect();
    //let config = match Config::build(&args) {
    let config = match Config::build(env::args()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("There have some issues on the reference: {}", e);
            process::exit(1);
        }
    };

    //println!("search: {}", config.query);
    //println!("file: {}", config.file_path);

    if let Err(e) = minigrep::run(config) {
        eprintln!("Program Error: {}", e);
        process::exit(1);
    }

}
