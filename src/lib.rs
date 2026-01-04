pub struct Config {
    pub file_path: String,
    pub search_key: String,
}

impl Config {
    pub fn build(args: Vec<String>) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough arguments. Usage: minigrep <search_key> <file_path>")
        }

        let config: Config = Config {
            file_path: args[2].clone(),
            search_key: args[1].clone(),
        };

        Ok(config)
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(config.file_path)?;

    println!("{content}");

    Ok(())
}