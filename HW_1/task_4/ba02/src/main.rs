use std::io::{self, Read};

fn main() {
    let bytes_len: usize;
    let mut buffer = String::new();

    match io::stdin().read_to_string(&mut buffer) {
        Ok(n) => {
            bytes_len = n;
        },
        Err(e) => {
            bytes_len = 0;
            println!("error: {}", e);
        }
    }

    let lw = calc_lines_and_words(&buffer);

    println!("{} {} {}", lw.0, lw.1, bytes_len);
}

fn calc_lines_and_words(buffer: &String) -> (u32, u32) {
    let mut lines = 0;
    let mut words = 0;
    let mut is_in_word = false;

    for c in buffer.chars() {
        match c {
            '\n' => {
                lines += 1;

                if is_in_word {
                    is_in_word = false;
                    words += 1;
                }
            }
            ' ' |
            '\t' => {
                if is_in_word {
                    is_in_word = false;
                    words += 1;
                }
            }
            _ => {
                is_in_word = true;
            }
        }
    }

    if is_in_word {
        words += 1;
    }

    (lines, words)
}
