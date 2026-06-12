mod brainfuck;

fn main() {
    let mut tape: Vec<u8> = vec![0];
    let mut pointer: usize = 0;

    //get the brainfuck code from file passsed into the program
    let source_file = std::env::args().nth(1).expect("Please provide a file");
    if !source_file.ends_with(".bf") && !source_file.ends_with(".b") {
        panic!("File must have .bf or .b extension");
    }
    let source = std::fs::read_to_string(source_file).expect("File couldn't be read");
    let commands = brainfuck::parse(&source);
    for command in commands {
        use brainfuck::BfCommand;
        command.execute(&mut tape, &mut pointer);
    }
}
