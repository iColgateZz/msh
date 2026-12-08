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
    let mut source = String::new();

    while !shell.exit_requested()
        && let Some(line) = input.read_line(!source.is_empty())
    {
        if let Some(line) = line.strip_suffix('\\') {
            source.push_str(line);
            continue;
        }
        source.push_str(&line);
        source.push('\n');
        match syntax::parse(&source) {
            Ok(script) => shell.run(&script),
            Err(syntax::Error::Incomplete) => continue,
            Err(syntax::Error::Invalid) => report_syntax_error(&mut shell),
        }
        source.clear();
    }

    if !source.is_empty() {
        report_syntax_error(&mut shell);
    }
    shell.wait_for_jobs();
    ExitCode::from(shell.last_status() as u8)
}

fn report_syntax_error(shell: &mut Shell) {
    eprintln!("msh: syntax error");
    shell.set_last_status(1);
}
