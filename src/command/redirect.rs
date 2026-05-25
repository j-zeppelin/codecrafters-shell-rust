use std::path::PathBuf;

pub enum RedirectKind {
    StdoutTruncate,
    StderrTruncate,
    StdoutAppend,
    StderrAppend,
}

impl TryFrom<&str> for RedirectKind {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            ">" | "1>" => Ok(Self::StdoutTruncate),
            "2>" => Ok(Self::StderrTruncate),

            ">>" | "1>>" => Ok(Self::StdoutAppend),
            "2>>" => Ok(Self::StderrAppend),

            _ => Err("not a redirect operator".to_string()),
        }
    }
}

pub struct Redirect {
    pub path: PathBuf,
    pub kind: RedirectKind,
}

impl Redirect {
    pub fn new(kind: RedirectKind, path: PathBuf) -> Self {
        Self { path, kind }
    }
}
