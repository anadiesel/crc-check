mod adler;
mod cli;
mod crc;

use std::env;
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

use cli::{Algorithm, Command, Config};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match cli::parse_args(args) {
        Ok(Command::Help) => {
            println!("{}", cli::USAGE);
            ExitCode::SUCCESS
        }
        Ok(Command::Run(config)) => match run(&config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(2)
            }
        },
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{}", cli::USAGE);
            ExitCode::from(2)
        }
    }
}

fn run(config: &Config) -> Result<(), String> {
    let mut file = File::open(&config.path)
        .map_err(|error| format!("cannot open {}: {error}", config.path.display()))?;
    let mut crc = crc::Crc32::new();
    let mut adler = adler::Adler32::new();
    let mut buffer = [0u8; 16 * 1024];

    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("read failed: {error}"))?;
        if read == 0 {
            break;
        }
        crc.update(&buffer[..read]);
        adler.update(&buffer[..read]);
    }

    let name = config.path.display();
    match config.algo {
        Algorithm::Crc32 => println!("{}", format_line("crc32", crc.finish(), &name)),
        Algorithm::Adler32 => println!("{}", format_line("adler32", adler.finish(), &name)),
        Algorithm::Both => {
            println!("{}", format_line("crc32", crc.finish(), &name));
            println!("{}", format_line("adler32", adler.finish(), &name));
        }
    }
    Ok(())
}

fn format_line(label: &str, value: u32, name: &dyn std::fmt::Display) -> String {
    format!("{label:<7} {value:08x} {name}")
}

#[cfg(test)]
mod tests {
    use super::format_line;

    #[test]
    fn formats_crc_line() {
        assert_eq!(
            format_line("crc32", 0xcbf4_3926, &"nginx.log"),
            "crc32   cbf43926 nginx.log"
        );
    }

    #[test]
    fn formats_adler_line() {
        assert_eq!(
            format_line("adler32", 0x091e_01de, &"nginx.log"),
            "adler32 091e01de nginx.log"
        );
    }
}
