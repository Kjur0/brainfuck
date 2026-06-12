pub enum Command {
    Right,
    Left,
    Increment,
    Decrement,
    Output,
    Input,
    Loop(Vec<Command>),
}

pub trait BfCommand {
    fn execute(&self, tape: &mut Vec<u8>, pointer: &mut usize);
}

impl BfCommand for Command {
    fn execute(&self, tape: &mut Vec<u8>, pointer: &mut usize) {
        match self {
            Command::Right => {
                *pointer += 1;
                if *pointer >= tape.len() {
                    tape.push(0);
                }
            }
            Command::Left => {
                if *pointer > 0 {
                    *pointer -= 1;
                } else {
                    *pointer = tape.len() - 1;
                }
            }
            Command::Increment => {
                tape[*pointer] = tape[*pointer].wrapping_add(1);
            }
            Command::Decrement => {
                tape[*pointer] = tape[*pointer].wrapping_sub(1);
            }
            Command::Output => {
                print!("{}", tape[*pointer] as char);
            }
            Command::Input => {
                let mut input = String::new();
                std::io::stdin()
                    .read_line(&mut input)
                    .expect("Failed to read input");
                tape[*pointer] = input.trim().parse::<u8>().expect("Invalid input");
            }
            Command::Loop(loop_commands) => {
                while tape[*pointer] != 0 {
                    for command in loop_commands {
                        command.execute(tape, pointer);
                    }
                }
            }
        }
    }
}

pub fn parse(code: &str) -> Vec<Command> {
    let mut commands = Vec::new();
    let mut stack = Vec::new();

    for c in code.chars() {
        match c {
            '>' => commands.push(Command::Right),
            '<' => commands.push(Command::Left),
            '+' => commands.push(Command::Increment),
            '-' => commands.push(Command::Decrement),
            '.' => commands.push(Command::Output),
            ',' => commands.push(Command::Input),
            '[' => stack.push(commands.len()),
            ']' => {
                if let Some(start) = stack.pop() {
                    let loop_commands = commands.drain(start..).collect();
                    commands.push(Command::Loop(loop_commands));
                } else {
                    panic!("Unmatched ']' at position {}", code.find(c).unwrap());
                }
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        panic!("Unmatched '[' at position {}", code.find('[').unwrap());
    }

    commands
}
