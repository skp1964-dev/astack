use std::io::{IsTerminal, Write};
use std::process::{Command, Stdio};

use anyhow::Result;

use crate::cli::{HelpArgs, ShellArg};
use crate::commands::Context;
use crate::guide;

pub fn run(_ctx: &Context, args: &HelpArgs) -> Result<u8> {
    let text = match &args.topic {
        Some(topic) => match guide::section(topic) {
            Some(section) => section,
            None => {
                eprintln!("astack: unknown help topic '{topic}'");
                eprintln!("topics: {}", guide::topics().join(", "));
                return Ok(1);
            }
        },
        None => guide::GUIDE.trim_end(),
    };

    if args.pager && std::io::stdout().is_terminal() && page(text) {
        return Ok(0);
    }
    println!("{text}");
    Ok(0)
}

fn page(text: &str) -> bool {
    let pager = std::env::var("ASTACK_PAGER")
        .or_else(|_| std::env::var("PAGER"))
        .unwrap_or_else(|_| "less -R".to_string());
    let mut parts = pager.split_whitespace();
    let Some(program) = parts.next() else {
        return false;
    };
    let Ok(mut child) = Command::new(program)
        .args(parts)
        .stdin(Stdio::piped())
        .spawn()
    else {
        return false;
    };
    if let Some(stdin) = child.stdin.as_mut() {
        if stdin.write_all(text.as_bytes()).is_err() {
            return false;
        }
        if !text.ends_with('\n') && stdin.write_all(b"\n").is_err() {
            return false;
        }
    }
    child.wait().map(|status| status.success()).unwrap_or(false)
}

pub fn completions(shell: ShellArg) -> Result<u8> {
    use clap::CommandFactory;
    let mut command = crate::cli::Cli::command();
    let shell: clap_complete::Shell = shell.into();
    clap_complete::generate(shell, &mut command, "astack", &mut std::io::stdout());
    Ok(0)
}

impl From<ShellArg> for clap_complete::Shell {
    fn from(shell: ShellArg) -> Self {
        match shell {
            ShellArg::Bash => Self::Bash,
            ShellArg::Zsh => Self::Zsh,
            ShellArg::Fish => Self::Fish,
            ShellArg::Powershell => Self::PowerShell,
            ShellArg::Elvish => Self::Elvish,
        }
    }
}
