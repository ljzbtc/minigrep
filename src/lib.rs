use std::env;

pub struct Config {
    pub file_path: String,
    pub search_key: String,
    pub case_ensitive: bool,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        let ignore_case = env::var("IGNORE_CASE").is_ok();
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a query string"),
        };

        let file_path = match args.next() {
            Some(arg) => arg,
            None => return Err("Didn't get a file path"),
        };

        Ok(Config {
            search_key: query,
            file_path,
            case_ensitive: ignore_case,
        })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(config.file_path)?;

    // println!("{content}");

    let result = if config.case_ensitive {
        search(&config.search_key, &content)
    } else {
        search_case_insensitive(&config.search_key, &content)
    };

    for line in result {
        println!("{}", line)
    }

    Ok(())
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(query))
        .collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn one_result() {
        let query = "safd";
        let contents = "\
        Rust : \nsafe
        fast
        ";

        assert_eq!(vec!["safe"], search(query, contents));
    }
}
