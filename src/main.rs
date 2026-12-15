mod cli;
mod commands;
mod config;
mod exec;
mod guide;
mod tools;
mod ui;

use clap::Parser;
use std::process::ExitCode;

use cli::{Cli, CliCommand};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("astack: {err:#}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<u8> {
    let ctx = commands::Context::new(&cli);
    match &cli.command {
        CliCommand::Status(args) => commands::status::run(&ctx, args),
        CliCommand::Index(args) => commands::index::run(&ctx, args),
        CliCommand::Sync => commands::sync::run(&ctx),
        CliCommand::Explore(args) => commands::explore::run(&ctx, args),
        CliCommand::Flows(args) => commands::flows::run(&ctx, args),
        CliCommand::Impact(args) => commands::impact::run(&ctx, args),
        CliCommand::Changes(args) => commands::changes::run(&ctx, args),
        CliCommand::Ask(args) => commands::ask::run(&ctx, args),
        CliCommand::Hubs(args) => commands::hubs::run(&ctx, args),
        CliCommand::Help(args) => commands::help::run(&ctx, args),
        CliCommand::Completions(args) => commands::help::completions(args.shell),
    }
}
