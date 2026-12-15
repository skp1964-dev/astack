use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{Context as _, Result};

#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
}

impl CommandSpec {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            cwd: None,
        }
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn cwd(mut self, path: impl Into<PathBuf>) -> Self {
        self.cwd = Some(path.into());
        self
    }

    pub fn display(&self) -> String {
        let mut parts = vec![quote(&self.program)];
        parts.extend(self.args.iter().map(|arg| quote(arg)));
        parts.join(" ")
    }
}

fn quote(value: &str) -> String {
    let needs_quotes = value.is_empty()
        || value
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '\'' | '"' | '$' | '`' | '\\'));
    if needs_quotes {
        format!("'{}'", value.replace('\'', "'\\''"))
    } else {
        value.to_string()
    }
}

#[derive(Debug)]
pub struct ToolOutput {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl ToolOutput {
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }
}

pub trait Runner {
    fn which(&self, program: &str) -> Option<PathBuf>;
    fn run(&self, spec: &CommandSpec) -> Result<ToolOutput>;
    fn capture(&self, spec: &CommandSpec) -> Result<ToolOutput>;
}

pub struct RealRunner {
    pub verbose: u8,
}

impl RealRunner {
    fn command(&self, spec: &CommandSpec) -> Command {
        if self.verbose > 0 {
            eprintln!("+ {}", spec.display());
        }
        let mut command = Command::new(&spec.program);
        command.args(&spec.args);
        if let Some(cwd) = &spec.cwd {
            command.current_dir(cwd);
        }
        command
    }
}

impl Runner for RealRunner {
    fn which(&self, program: &str) -> Option<PathBuf> {
        which::which(program).ok()
    }

    fn run(&self, spec: &CommandSpec) -> Result<ToolOutput> {
        let status = self
            .command(spec)
            .status()
            .with_context(|| format!("failed to start {}", spec.program))?;
        Ok(ToolOutput {
            code: status.code(),
            stdout: String::new(),
            stderr: String::new(),
        })
    }

    fn capture(&self, spec: &CommandSpec) -> Result<ToolOutput> {
        let output = self
            .command(spec)
            .stdin(Stdio::null())
            .output()
            .with_context(|| format!("failed to start {}", spec.program))?;
        Ok(ToolOutput {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

pub struct DryRunRunner;

impl Runner for DryRunRunner {
    fn which(&self, program: &str) -> Option<PathBuf> {
        Some(PathBuf::from(program))
    }

    fn run(&self, spec: &CommandSpec) -> Result<ToolOutput> {
        eprintln!("+ {}", spec.display());
        Ok(ToolOutput {
            code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
        })
    }

    fn capture(&self, spec: &CommandSpec) -> Result<ToolOutput> {
        self.run(spec)
    }
}
