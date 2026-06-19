use std::path::PathBuf;

pub const USAGE: &str = "usage: crc <file> [--algo crc32|adler32|both]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Crc32,
    Adler32,
    Both,
}

impl Algorithm {
    pub fn from_flag(value: &str) -> Result<Self, String> {
        match value {
            "crc32" => Ok(Self::Crc32),
            "adler32" => Ok(Self::Adler32),
            "both" => Ok(Self::Both),
            other => Err(format!("unknown algorithm: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub path: PathBuf,
    pub algo: Algorithm,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Run(Config),
    Help,
}

pub fn parse_args(args: Vec<String>) -> Result<Command, String> {
    let mut path: Option<PathBuf> = None;
    let mut algo = Algorithm::Crc32;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        if arg.as_str() == "-h" || arg.as_str() == "--help" {
            return Ok(Command::Help);
        }
        if let Some(value) = arg.strip_prefix("--algo=") {
            algo = Algorithm::from_flag(value)?;
            index += 1;
            continue;
        }
        match arg.as_str() {
            "-a" | "--algo" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "missing value for --algo".to_string())?;
                algo = Algorithm::from_flag(value)?;
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if path.is_some() {
                    return Err("expected exactly one file path".to_string());
                }
                path = Some(PathBuf::from(value));
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "missing file path".to_string())?;
    Ok(Command::Run(Config { path, algo }))
}

#[cfg(test)]
mod tests {
    use super::{parse_args, Algorithm, Command};
    use std::path::PathBuf;

    #[test]
    fn defaults_to_crc32() {
        let command = parse_args(vec!["nginx.log".to_string()]).unwrap();
        assert_eq!(
            command,
            Command::Run(super::Config {
                path: PathBuf::from("nginx.log"),
                algo: Algorithm::Crc32,
            })
        );
    }

    #[test]
    fn parses_long_flag() {
        let command = parse_args(vec![
            "nginx.log".to_string(),
            "--algo".to_string(),
            "adler32".to_string(),
        ])
        .unwrap();
        match command {
            Command::Run(config) => assert_eq!(config.algo, Algorithm::Adler32),
            Command::Help => panic!("expected a run command"),
        }
    }

    #[test]
    fn parses_equals_form() {
        let command = parse_args(vec![
            "--algo=both".to_string(),
            "nginx.log".to_string(),
        ])
        .unwrap();
        match command {
            Command::Run(config) => assert_eq!(config.algo, Algorithm::Both),
            Command::Help => panic!("expected a run command"),
        }
    }

    #[test]
    fn rejects_unknown_algorithm() {
        let error = parse_args(vec![
            "nginx.log".to_string(),
            "--algo".to_string(),
            "md5".to_string(),
        ])
        .unwrap_err();
        assert!(error.contains("unknown algorithm"));
    }

    #[test]
    fn rejects_extra_path() {
        let error = parse_args(vec!["one.log".to_string(), "two.log".to_string()]).unwrap_err();
        assert!(error.contains("exactly one file"));
    }

    #[test]
    fn help_wins() {
        let command = parse_args(vec!["--help".to_string()]).unwrap();
        assert_eq!(command, Command::Help);
    }
}
