use std::io::stdin;
use std::process::Command;

fn main() -> std::io::Result<()> {
    loop {
        let mut line = String::new();
        if stdin().read_line(&mut line)? == 0 {
            break;
        }
        let mut parts = line.split_whitespace();
        let Some(command) = parts.next() else{
            continue;
        };
        if command == "exit"{
            break;
        }
        if command == "cd"{
            let dir = parts.next().map(std::path::PathBuf::from).or_else(std::env::home_dir);
            if let Some(dir) = dir {
                if let Err(err) = std::env::set_current_dir(dir) {
                    eprintln!("cd: {err}");
                }
            }
            continue;
        }
        if let Err(err) = Command::new(command).args(parts).status(){
            eprintln!("{err}");
        }
    }
    Ok(())
}
