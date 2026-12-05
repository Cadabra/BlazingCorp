use std::io::{self, Read};

fn main() {
    let mut buffer = String::new();

    match io::stdin().read_to_string(&mut buffer) {
        Ok(n) => {
            println!("{}", n);
        },
        Err(e) => {
            println!("error: {}", e);
        }
    }
}
