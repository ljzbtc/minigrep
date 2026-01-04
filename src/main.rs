use std::env;
use std::fs;
use std::fs::read_to_string;


fn main() {
    let args:Vec<String>=env::args().collect();


    print!("{}",args.len());

    println!("{},{}",args[0],args[1]);

    let file_path=&args[2];
    let search_key=&args[1];
    
    println!("you are searching {} in {}",search_key,file_path);

    let content = std::fs::read_to_string(file_path).expect("can not read");

    println!("{content}")
    
}
