use rustyline::{DefaultEditor, error::ReadlineError};
use std::process::Command;

fn main() -> rustyline::Result<()> {
    let mut editor  = DefaultEditor::new()?;
    loop {
        let prompt = format!("{}$", std::env::current_dir()?.display());

        let line = match editor.readline(&prompt) {
            Ok(line) => line,
            Err(ReadlineError::Eof) => break,
            Err(ReadlineError::Interrupted) => continue,
            Err(err) => return Err(err),
        };
        let mut parts = line.split_whitespace();
        let Some(command) = parts.next() else{
            continue;
        };
        editor.add_history_entry(line.as_str())?;
        match command {
            "exit" => break,
            "cd" => {
                let dir = parts.next()
                    .map(std::path::PathBuf::from)
                    .or_else(std::env::home_dir);
                if let Some(dir) = dir {
                    if let Err(err) = std::env::set_current_dir(dir) {
                        eprintln!("cd: {err}");
                    }
                }
            }
            _ => {
                if let Err(err) = Command::new(command).args(parts).spawn() {
                    eprintln!("{err}");
                }
            }
        }
    }
    Ok(())
}
