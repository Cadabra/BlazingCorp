use std::io::Read;
use std::process::{ChildStdout, Command, Stdio};

pub struct Shell {}

impl Shell {
    pub fn exec(cmd: &str) -> (i32, String) {
        if cmd.is_empty() {
            return (0, "".to_string());
        }

        let commands = Shell::input2commands(&cmd);

        let mut prev: Option<ChildStdout> = None;
        let mut last_status = 0;

        for mut command in commands {
            command.stdout(Stdio::piped());
            if let Some(stdout) = prev.take() {
                command.stdin(stdout);
            }

            let child = command.spawn();

            match child {
                Ok(mut c) => {
                    last_status = c.wait().unwrap().code().unwrap();

                    if last_status > 0
                    {
                        return (last_status, "".to_string());
                    }

                    prev = Some(c.stdout.take().unwrap());
                }
                Err(_) => {
                    let program = command.get_program().to_str().unwrap();
                    return (last_status, format!("The term '{program}' is not recognized"));
                }
            }
        }

        (last_status, Shell::get_last_output(prev))
    }

    fn input2commands(input: &str) -> Vec<Command> {
        let command_lines = input.split("|").collect::<Vec<&str>>();
        let mut commands: Vec<Command> = Vec::with_capacity(command_lines.len());

        for line in command_lines {
            let params = line
                .split(" ")
                .filter(|s| !s.is_empty())
                .collect::<Vec<&str>>();

            let mut command = Command::new(params[0]);

            command.args(&params[1..]).stderr(Stdio::null());

            commands.push(command);
        }

        commands
    }

    fn get_last_output(stdout: Option<ChildStdout>) -> String {
        let mut result = "".to_string();

        if let Some(mut out) = stdout {
            let mut output = Vec::new();
            out.read_to_end(&mut output).unwrap();

            result = std::str::from_utf8(&output).unwrap().to_string()
        }

        result
    }
}
