use shell::Shell;
use std::io;

fn main() {
    loop {
        eprint!("blazing_shell>");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let trimmed_input = input.trim();

        if trimmed_input == "exit" {
            break;
        }

        let (status, output ) = Shell::exec(trimmed_input);

        if status > 0 {
            println!("exit status: {}", status);
        } else {
            println!("{}", output);
        }
    }
}
