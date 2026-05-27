#[cfg(unix)]
use std::path::Path;
use std::{env, fs, os::unix::fs::PermissionsExt, path::PathBuf};

pub fn find_in_path(cmd: &str) -> Option<PathBuf> {
    let os_path = env::var_os("PATH")?;
    let paths = env::split_paths(&os_path);

    for path in paths {
        let full_path = path.join(cmd);

        if is_executable(&full_path) {
            return Some(full_path);
        }
    }

    None
}

pub fn find_all_executables() -> Vec<String> {
    let Some(os_path) = env::var_os("PATH") else {
        return vec![];
    };
    let paths = env::split_paths(&os_path);

    let mut executables: Vec<String> = Vec::new();
    for path in paths {
        let Ok(filenames) = filenames(&path) else {
            continue;
        };

        for filename in filenames {
            let full_path = path.join(filename);

            if is_executable(&full_path) {
                let Some(file_name) = full_path.file_name() else {
                    continue;
                };

                executables.push(file_name.to_string_lossy().to_string());
            }
        }
    }
    executables
}

fn filenames(path: &PathBuf) -> std::io::Result<Vec<String>> {
    fs::read_dir(path)?
        .map(|entry| {
            let entry = entry?;
            Ok(entry.file_name().to_string_lossy().to_string())
        })
        .collect()
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    match path.metadata() {
        Ok(m) => m.is_file() && (m.permissions().mode() & 0o111 != 0),
        Err(_) => false,
    }
}

#[cfg(windows)]
fn is_executable(path: PathBuf) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let lower = ext.to_lowercase();
            lower == "exe" || lower == "bat" || lower == "cmd" || lower == "com"
        })
        .unwrap_or(false)
}
