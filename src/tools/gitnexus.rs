use std::path::Path;

use serde_json::Value;

use crate::exec::CommandSpec;

pub fn analyze(
    program: &str,
    path: &Path,
    force: bool,
    skip_agents_md: bool,
    skip_skills: bool,
) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("analyze")
        .arg(path.display().to_string());
    if force {
        spec = spec.arg("-f");
    }
    if skip_agents_md {
        spec = spec.arg("--skip-agents-md");
    }
    if skip_skills {
        spec = spec.arg("--skip-skills");
    }
    spec
}

pub fn status(program: &str, path: &Path) -> CommandSpec {
    CommandSpec::new(program)
        .arg("status")
        .arg("--json")
        .cwd(path)
}

pub fn query(program: &str, path: &Path, concept: &[String], limit: Option<usize>) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("query")
        .args(concept.to_vec())
        .arg("-r")
        .arg(path.display().to_string());
    if let Some(limit) = limit {
        spec = spec.arg("--limit").arg(limit.to_string());
    }
    spec
}

pub fn impact(
    program: &str,
    path: &Path,
    symbol: &str,
    direction: &str,
    depth: u8,
    include_tests: bool,
) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("impact")
        .arg(symbol)
        .arg("-r")
        .arg(path.display().to_string())
        .arg("--direction")
        .arg(direction)
        .arg("--depth")
        .arg(depth.to_string());
    if include_tests {
        spec = spec.arg("--include-tests");
    }
    spec
}

pub fn detect_changes(
    program: &str,
    path: &Path,
    scope: &str,
    base_ref: Option<&str>,
    branch: Option<&str>,
) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("detect-changes")
        .arg("-r")
        .arg(path.display().to_string())
        .arg("--scope")
        .arg(scope);
    if let Some(base_ref) = base_ref {
        spec = spec.arg("--base-ref").arg(base_ref);
    }
    if let Some(branch) = branch {
        spec = spec.arg("--branch").arg(branch);
    }
    spec
}

/// GitNexus prints a banner line before its JSON. Start at the first brace.
pub fn parse_status(stdout: &str) -> Option<Value> {
    let start = stdout.find('{')?;
    serde_json::from_str(&stdout[start..]).ok()
}
