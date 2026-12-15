use std::path::Path;

use serde_json::Value;

use crate::exec::CommandSpec;

pub fn init(program: &str, path: &Path) -> CommandSpec {
    CommandSpec::new(program)
        .arg("init")
        .arg(path.display().to_string())
        .arg("-y")
}

pub fn index(program: &str, path: &Path) -> CommandSpec {
    CommandSpec::new(program)
        .arg("index")
        .arg(path.display().to_string())
}

pub fn sync(program: &str, path: &Path) -> CommandSpec {
    CommandSpec::new(program)
        .arg("sync")
        .arg(path.display().to_string())
}

pub fn status(program: &str, path: &Path) -> CommandSpec {
    CommandSpec::new(program)
        .arg("status")
        .arg(path.display().to_string())
        .arg("--json")
}

pub fn explore(
    program: &str,
    path: &Path,
    query: &[String],
    max_files: Option<usize>,
) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("explore")
        .args(query.to_vec())
        .cwd(path);
    if let Some(max_files) = max_files {
        spec = spec.arg("--max-files").arg(max_files.to_string());
    }
    spec
}

pub fn impact(program: &str, path: &Path, symbol: &str, depth: u8) -> CommandSpec {
    CommandSpec::new(program)
        .arg("impact")
        .arg(symbol)
        .arg("--depth")
        .arg(depth.to_string())
        .cwd(path)
}

pub fn parse_status(stdout: &str) -> Option<Value> {
    serde_json::from_str(stdout.trim()).ok()
}
