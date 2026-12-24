use std::io::{stdin, stdout, Write};
use std::process::Command;

fn main() -> std::io::Result<()> {
    loop {
        print!("{}$", std::env::current_dir()?.display());
        stdout().flush()?;
        
        let mut line = String::new();
        if stdin().read_line(&mut line)? == 0 {
            break;
        }
        let mut parts = line.split_whitespace();
        let Some(command) = parts.next() else{
            continue;
        };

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
