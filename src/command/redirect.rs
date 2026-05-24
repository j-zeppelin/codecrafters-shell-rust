use std::path::PathBuf;

pub enum RedirectTarget {
    Stdout,
    Stderr,
}

impl TryFrom<&str> for RedirectTarget {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            ">" => Ok(Self::Stdout),
            "1>" => Ok(Self::Stdout),
            "2>" => Ok(Self::Stderr),
            _ => Err("not a redirect operator".to_string()),
        }
    }
}

pub struct Redirect {
    pub target: RedirectTarget,
    pub path: PathBuf,
}

impl Redirect {
    pub fn new(target: RedirectTarget, path: PathBuf) -> Self {
        Self { target, path }
    }
}
