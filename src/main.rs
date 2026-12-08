mod glob;
mod input;
mod shell;
mod signal;
mod syntax;

use std::process::ExitCode;

use input::Input;
use shell::Shell;

fn main() -> ExitCode {
    let mut shell = match Shell::new() {
        Ok(shell) => shell,
        Err(error) => {
            eprintln!("msh: {error}");
            return ExitCode::FAILURE;
        }
    };
    signal::survive_interrupts();
    let mut input = Input::open();

    while !shell.exit_requested()
        && let Some(text) = input.read()
    {
        match syntax::parse(&text) {
            Some(script) => shell.run(&script),
            None => {
                eprintln!("msh: syntax error");
                shell.set_last_status(1);
            }
        }
    }

    ExitCode::from(shell.last_status() as u8)
}
