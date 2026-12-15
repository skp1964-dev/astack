use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::Result;
use serde_json::{Value, json};

use crate::cli::StatusArgs;
use crate::commands::Context;
use crate::tools::{self, Tool, codegraph, gitnexus, graphify};

pub fn run(ctx: &Context, _args: &StatusArgs) -> Result<u8> {
    let reports: Vec<Report> = Tool::ALL.iter().map(|tool| inspect(ctx, *tool)).collect();
    let healthy = reports
        .iter()
        .all(|report| report.present && report.indexed);

    if ctx.json {
        let tools: Vec<Value> = reports.iter().map(Report::to_json).collect();
        let payload = json!({
            "project": ctx.root.display().to_string(),
            "healthy": healthy,
            "tools": tools,
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        print_human(ctx, &reports);
    }

    Ok(if healthy { 0 } else { 3 })
}

struct Report {
    tool: Tool,
    present: bool,
    version: Option<String>,
    indexed: bool,
    stale: bool,
    age: Option<String>,
    summary: Option<String>,
}

impl Report {
    fn to_json(&self) -> Value {
        json!({
            "name": self.tool.binary(),
            "label": self.tool.label(),
            "present": self.present,
            "version": self.version,
            "index": self.tool.index_path(),
            "indexed": self.indexed,
            "stale": self.stale,
            "age": self.age,
            "summary": self.summary,
        })
    }
}

fn inspect(ctx: &Context, tool: Tool) -> Report {
    let program = ctx.program(tool);
    let present = ctx.runner.which(&program).is_some();
    let version = if present {
        tools::version(ctx.runner.as_ref(), &program)
    } else {
        None
    };

    let index_path = ctx.root.join(tool.index_path());
    let indexed = index_path.exists();
    let indexed_at = if indexed {
        newest_mtime(&index_path)
    } else {
        None
    };
    let stale = matches!(
        (indexed_at, head_time(&ctx.root)),
        (Some(indexed), Some(head)) if indexed < head
    );
    let age = indexed_at.map(age);

    let summary = if present {
        match tool {
            Tool::Codegraph => codegraph_summary(ctx, &program),
            Tool::Gitnexus => gitnexus_summary(ctx, &program),
            Tool::Graphify => graphify_summary(ctx),
        }
    } else {
        None
    };

    Report {
        tool,
        present,
        version,
        indexed,
        stale,
        age,
        summary,
    }
}

fn print_human(ctx: &Context, reports: &[Report]) {
    println!("{} {}", ctx.ui.heading("project:"), ctx.root.display());
    let width = reports
        .iter()
        .map(|report| report.tool.binary().len())
        .max()
        .unwrap_or(0);

    for report in reports {
        let name = format!("{:width$}", report.tool.binary(), width = width);
        if !report.present {
            println!(
                "  {}  {}  {}",
                name,
                ctx.ui.error("MISSING"),
                report.tool.install_hint()
            );
            continue;
        }

        let version = report.version.as_deref().unwrap_or("?");
        if !report.indexed {
            println!(
                "  {}  {:<10}  {}  run `astack index --only {}`",
                name,
                version,
                ctx.ui.warn("no index"),
                target_name(report.tool)
            );
            continue;
        }

        let freshness = if report.stale {
            ctx.ui.warn("stale (older than HEAD)")
        } else if let Some(age) = &report.age {
            ctx.ui.dim(&format!("{age} ago"))
        } else {
            String::new()
        };
        let summary = report.summary.as_deref().unwrap_or("indexed");
        println!(
            "  {}  {:<10}  {:<13}  {}  {}",
            name,
            version,
            report.tool.index_path(),
            summary,
            freshness
        );
    }

    println!();
    if reports.iter().any(|report| !report.present) {
        println!("next: install the missing tools");
    } else if reports.iter().any(|report| !report.indexed) {
        println!("next: astack index");
    } else if reports.iter().any(|report| report.stale) {
        println!("next: astack sync");
    } else {
        println!("{} all indexes ready", ctx.ui.ok("ok:"));
    }
}

fn target_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Codegraph => "code",
        Tool::Gitnexus => "flows",
        Tool::Graphify => "graph",
    }
}

fn codegraph_summary(ctx: &Context, program: &str) -> Option<String> {
    let output = ctx
        .runner
        .capture(&codegraph::status(program, &ctx.root))
        .ok()?;
    if !output.success() {
        return None;
    }
    let value = codegraph::parse_status(&output.stdout)?;
    let files = value.get("fileCount").and_then(Value::as_u64).unwrap_or(0);
    let nodes = value.get("nodeCount").and_then(Value::as_u64).unwrap_or(0);
    let edges = value.get("edgeCount").and_then(Value::as_u64).unwrap_or(0);
    let languages = value
        .get("languages")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    let pending = value
        .pointer("/pendingChanges/modified")
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let mut summary = format!(
        "{}, {}, {}",
        count(files, "file", "files"),
        count(nodes, "node", "nodes"),
        count(edges, "edge", "edges")
    );
    if !languages.is_empty() {
        summary.push_str(&format!(" [{languages}]"));
    }
    if pending > 0 {
        summary.push_str(&format!(" · {pending} pending"));
    }
    Some(summary)
}

fn gitnexus_summary(ctx: &Context, program: &str) -> Option<String> {
    let output = ctx
        .runner
        .capture(&gitnexus::status(program, &ctx.root))
        .ok()?;
    let value = gitnexus::parse_status(&output.stdout)?;
    let status = value
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let commit = value
        .pointer("/index/commit")
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut summary = status.to_string();
    if !commit.is_empty() {
        summary.push_str(&format!(" · {}", &commit[..commit.len().min(8)]));
    }
    Some(summary)
}

fn graphify_summary(ctx: &Context) -> Option<String> {
    let path = ctx.root.join("graphify-out/graph.json");
    let (nodes, edges) = graphify::graph_counts(&path)?;
    Some(format!(
        "{}, {}",
        count(nodes as u64, "node", "nodes"),
        count(edges as u64, "edge", "edges")
    ))
}

fn count(value: u64, singular: &str, plural: &str) -> String {
    format!("{value} {}", if value == 1 { singular } else { plural })
}

fn newest_mtime(path: &Path) -> Option<SystemTime> {
    let metadata = std::fs::metadata(path).ok()?;
    if metadata.is_file() {
        return metadata.modified().ok();
    }
    let mut newest = metadata.modified().ok();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) {
                newest = Some(match newest {
                    Some(current) if current > modified => current,
                    _ => modified,
                });
            }
        }
    }
    newest
}

fn head_time(root: &Path) -> Option<SystemTime> {
    let output = std::process::Command::new("git")
        .args(["log", "-1", "--format=%ct"])
        .current_dir(root)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let seconds: u64 = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse()
        .ok()?;
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

fn age(time: SystemTime) -> String {
    let seconds = SystemTime::now()
        .duration_since(time)
        .unwrap_or_default()
        .as_secs();
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3_600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h", seconds / 3_600)
    } else {
        format!("{}d", seconds / 86_400)
    }
}
