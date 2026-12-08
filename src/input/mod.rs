mod helper;

use std::io::{self, BufRead, IsTerminal};
use std::path::PathBuf;

use rustyline::Editor;
use rustyline::error::ReadlineError;
use rustyline::history::DefaultHistory;

use helper::EditorHelper;

pub enum Input {
    Interactive {
        editor: Box<Editor<EditorHelper, DefaultHistory>>,
        history: Option<PathBuf>,
    },
    Script(io::Lines<io::StdinLock<'static>>),
}

impl Input {
    pub fn open() -> Self {
        if io::stdin().is_terminal()
            && let Ok(mut editor) = Editor::new()
        {
            editor.set_helper(Some(EditorHelper::default()));
            let history =
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".msh_history"));
            if let Some(path) = &history {
                let _ = editor.load_history(path);
            }
            return Input::Interactive {
                editor: Box::new(editor),
                history,
            };
        }
        Input::Script(io::stdin().lock().lines())
    }

    pub fn read_line(&mut self, continued: bool) -> Option<String> {
        match self {
            Input::Script(lines) => lines.next()?.ok(),
            Input::Interactive { editor, history } => loop {
                match editor.readline(if continued { "> " } else { "msh> " }) {
                    Ok(line) => {
                        let _ = editor.add_history_entry(&line);
                        if let Some(path) = history {
                            let _ = editor.save_history(path);
                        }
                        return Some(line);
                    }
                    Err(ReadlineError::Interrupted) => continue,
                    Err(_) => return None,
                }
            },
        }
    }
}
