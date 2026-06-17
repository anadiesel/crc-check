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
