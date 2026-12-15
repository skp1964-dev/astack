use std::path::Path;

use crate::exec::CommandSpec;

pub fn update(program: &str, path: &Path, force: bool) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("update")
        .arg(path.display().to_string());
    if force {
        spec = spec.arg("--force");
    }
    spec
}

pub fn query(
    program: &str,
    graph: &Path,
    question: &str,
    budget: Option<usize>,
    depth: Option<u8>,
) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("query")
        .arg(question)
        .arg("--graph")
        .arg(graph.display().to_string());
    if let Some(budget) = budget {
        spec = spec.arg("--budget").arg(budget.to_string());
    }
    if let Some(depth) = depth {
        spec = spec.arg("--depth").arg(depth.to_string());
    }
    spec
}

pub fn affected(program: &str, graph: &Path, symbol: &str, depth: u8) -> CommandSpec {
    CommandSpec::new(program)
        .arg("affected")
        .arg(symbol)
        .arg("--depth")
        .arg(depth.to_string())
        .arg("--graph")
        .arg(graph.display().to_string())
}

pub fn god_nodes(program: &str, graph: &Path, top: usize, json: bool) -> CommandSpec {
    let mut spec = CommandSpec::new(program)
        .arg("god-nodes")
        .arg("--top")
        .arg(top.to_string())
        .arg("--graph")
        .arg(graph.display().to_string());
    if json {
        spec = spec.arg("--json");
    }
    spec
}

pub fn save_result(program: &str, question: &str, answer: &str) -> CommandSpec {
    CommandSpec::new(program)
        .arg("save-result")
        .arg("--question")
        .arg(question)
        .arg("--answer")
        .arg(answer)
}

pub fn graph_counts(path: &Path) -> Option<(usize, usize)> {
    let metadata = std::fs::metadata(path).ok()?;
    if metadata.len() > 50 * 1024 * 1024 {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let nodes = value.get("nodes")?.as_array()?.len();
    // Graphify writes "links"; accept "edges" too for portability.
    let edges = value
        .get("edges")
        .or_else(|| value.get("links"))
        .and_then(|edges| edges.as_array())
        .map(|edges| edges.len())
        .unwrap_or(0);
    Some((nodes, edges))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_graphify_links_as_edges() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("graph.json");
        std::fs::write(&path, r#"{"nodes":[{},{}],"links":[{}]}"#).expect("write graph");
        assert_eq!(graph_counts(&path), Some((2, 1)));
    }

    #[test]
    fn ignores_oversized_graphs() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("graph.json");
        std::fs::write(&path, "{}").expect("write graph");
        assert_eq!(graph_counts(&path), None);
    }
}
