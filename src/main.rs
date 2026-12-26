use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let filename: &String = &args[1];
    let encryption_key: &String = &args[2];

    let mut data: Vec<u8> = fs::read(filename).expect("uable to open and read file");
    for byte in data.iter_mut() {
        *byte ^= encryption_key.as_bytes()[0]; 
    }

    fs::write(filename, data).expect("unable to write");
    println!("Encrypting {}...", filename);
}
