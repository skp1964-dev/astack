use crate::exec::{CommandSpec, Runner};

pub mod codegraph;
pub mod gitnexus;
pub mod graphify;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Codegraph,
    Gitnexus,
    Graphify,
}

impl Tool {
    pub const ALL: [Tool; 3] = [Tool::Codegraph, Tool::Gitnexus, Tool::Graphify];

    pub fn binary(self) -> &'static str {
        match self {
            Self::Codegraph => "codegraph",
            Self::Gitnexus => "gitnexus",
            Self::Graphify => "graphify",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Codegraph => "CodeGraph",
            Self::Gitnexus => "GitNexus",
            Self::Graphify => "Graphify",
        }
    }

    pub fn index_path(self) -> &'static str {
        match self {
            Self::Codegraph => ".codegraph",
            Self::Gitnexus => ".gitnexus",
            Self::Graphify => "graphify-out",
        }
    }

    pub fn install_hint(self) -> &'static str {
        match self {
            Self::Codegraph => "install CodeGraph: https://github.com/colbymchenry/codegraph",
            Self::Gitnexus => "install GitNexus: npm i -g gitnexus (noncommercial license)",
            Self::Graphify => "install Graphify: uv tool install graphifyy",
        }
    }
}

pub fn version(runner: &dyn Runner, program: &str) -> Option<String> {
    let output = runner
        .capture(&CommandSpec::new(program).arg("--version"))
        .ok()?;
    let text = if output.stdout.trim().is_empty() {
        output.stderr
    } else {
        output.stdout
    };
    let line = text.lines().find(|line| !line.trim().is_empty())?.trim();
    Some(line.strip_prefix("graphify ").unwrap_or(line).to_string())
}
