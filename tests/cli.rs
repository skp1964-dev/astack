use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::prelude::*;
use predicates::prelude::*;
use tempfile::TempDir;

struct Fixture {
    dir: TempDir,
    log: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn new(tools: &[&str]) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).expect("bin");
        let log = dir.path().join("calls.log");
        for tool in tools {
            write_tool(&bin, tool);
        }
        Self { dir, log, bin }
    }

    fn project(&self) -> &Path {
        self.dir.path()
    }

    fn command(&self) -> Command {
        let mut command = Command::cargo_bin("astack").expect("binary");
        command.current_dir(self.project());
        // Keep only system directories so real graph tools are never found.
        let path = format!("{}:/usr/bin:/bin", self.bin.display());
        command.env("PATH", path);
        command.env("ASTACK_TEST_LOG", &self.log);
        command
    }

    fn calls(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }

    fn create_indexes(&self) {
        fs::create_dir_all(self.project().join(".codegraph")).expect("codegraph index");
        fs::create_dir_all(self.project().join(".gitnexus")).expect("gitnexus index");
        let graph_dir = self.project().join("graphify-out");
        fs::create_dir_all(&graph_dir).expect("graphify dir");
        fs::write(
            graph_dir.join("graph.json"),
            r#"{"nodes":[{"id":"a"},{"id":"b"}],"edges":[{"from":"a","to":"b"}]}"#,
        )
        .expect("graph json");
    }
}

fn write_tool(bin: &Path, name: &str) {
    let script = r#"#!/usr/bin/env bash
name=$(basename "$0")
printf '%s' "$name" >> "$ASTACK_TEST_LOG"
for a in "$@"; do printf ' %s' "$a" >> "$ASTACK_TEST_LOG"; done
printf '\n' >> "$ASTACK_TEST_LOG"
case "$name" in
  codegraph)
    if [ "$1" = "--version" ]; then echo "1.6.2"; exit 0; fi
    if [ "$1" = "status" ]; then echo '{{"initialized":true,"fileCount":1,"nodeCount":2,"edgeCount":1,"languages":["rust"],"reindexRecommended":false,"pendingChanges":{{"added":0,"modified":0,"removed":0}}}}'; exit 0; fi
    ;;
  gitnexus)
    if [ "$1" = "--version" ]; then echo "1.6.12"; exit 0; fi
    if [ "$1" = "status" ]; then echo "GitNexus Status (1.6.12)"; echo '{{"status":"up-to-date","index":{{"indexedAt":"2026-01-01T00:00:00Z"}}}}'; exit 0; fi
    ;;
  graphify)
    if [ "$1" = "--version" ]; then echo "graphify 0.9.126"; exit 0; fi
    ;;
esac
echo "fake output from $name"
exit 0
"#;
    let path = bin.join(name);
    fs::write(&path, script).expect("write tool");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).expect("chmod");
    }
}

#[test]
fn short_help_is_clap_style() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture
        .command()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("status"))
        .stdout(predicate::str::contains("index"));
}

#[test]
fn long_help_prints_the_guide() {
    let fixture = Fixture::new(&[]);
    fixture
        .command()
        .arg("help")
        .assert()
        .success()
        .stdout(predicate::str::contains("QUICK START").or(predicate::str::contains("Quick start")))
        .stdout(predicate::str::contains("astack index"));
}

#[test]
fn help_topic_prints_one_section() {
    let fixture = Fixture::new(&[]);
    fixture
        .command()
        .args(["help", "index"])
        .assert()
        .success()
        .stdout(predicate::str::contains("## astack index"))
        .stdout(predicate::str::contains("--only"))
        .stdout(predicate::str::contains("## astack sync").not());
}

#[test]
fn help_unknown_topic_exits_one() {
    let fixture = Fixture::new(&[]);
    fixture
        .command()
        .args(["help", "nonsense"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("unknown help topic"));
}

#[test]
fn index_builds_all_three_in_order() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture.command().arg("index").assert().success();

    let calls = fixture.calls();
    let codegraph = calls.find("codegraph init").expect("codegraph init");
    let gitnexus = calls.find("gitnexus analyze").expect("gitnexus analyze");
    let graphify = calls.find("graphify update").expect("graphify update");
    assert!(codegraph < gitnexus, "codegraph must run first");
    assert!(gitnexus < graphify, "gitnexus must run second");
    assert!(calls.contains("--skip-agents-md"));
    assert!(calls.contains("--skip-skills"));
}

#[test]
fn index_only_flows_runs_one_tool() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture
        .command()
        .args(["index", "--only", "flows"])
        .assert()
        .success();

    let calls = fixture.calls();
    assert!(calls.contains("gitnexus analyze"));
    assert!(!calls.contains("codegraph"));
    assert!(!calls.contains("graphify"));
}

#[test]
fn index_dry_run_prints_commands_without_running() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture
        .command()
        .args(["--dry-run", "index"])
        .assert()
        .success()
        .stderr(predicate::str::contains("+ codegraph init"))
        .stderr(predicate::str::contains("+ gitnexus analyze"))
        .stderr(predicate::str::contains("+ graphify update"));

    assert!(fixture.calls().is_empty(), "dry run must not call tools");
}

#[test]
fn status_reports_missing_tools() {
    let fixture = Fixture::new(&["codegraph", "graphify"]);
    fixture
        .command()
        .arg("status")
        .assert()
        .code(3)
        .stdout(predicate::str::contains("MISSING"));
}

#[test]
fn status_json_reports_health() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture.create_indexes();
    fixture
        .command()
        .args(["--json", "status"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"healthy\": true"))
        .stdout(predicate::str::contains("\"name\": \"codegraph\""));
}

#[test]
fn impact_fans_out_to_every_index() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture.create_indexes();
    fixture
        .command()
        .args(["impact", "validate_token"])
        .assert()
        .success();

    let calls = fixture.calls();
    assert!(calls.contains("codegraph impact validate_token"));
    assert!(calls.contains("gitnexus impact validate_token"));
    assert!(calls.contains("graphify affected validate_token"));
}

#[test]
fn impact_without_indexes_exits_three() {
    let fixture = Fixture::new(&["codegraph", "gitnexus", "graphify"]);
    fixture
        .command()
        .args(["impact", "anything"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("no indexes"));
}

#[test]
fn changes_requires_a_gitnexus_index() {
    let fixture = Fixture::new(&["gitnexus"]);
    fixture
        .command()
        .arg("changes")
        .assert()
        .code(3)
        .stderr(predicate::str::contains("no GitNexus index"));
}

#[test]
fn ask_requires_a_graph() {
    let fixture = Fixture::new(&["graphify"]);
    fixture
        .command()
        .args(["ask", "how does auth work"])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("no Graphify graph"));
}

#[test]
fn unknown_command_is_a_usage_error() {
    let fixture = Fixture::new(&[]);
    fixture
        .command()
        .arg("nonsense")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("unrecognized subcommand"));
}
