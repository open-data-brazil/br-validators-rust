#![forbid(unsafe_code)]
//! Entrada e contrato de saída da CLI.

pub mod args;
pub mod commands;
pub mod input;
pub mod output;
use args::Args;
use clap::CommandFactory;
use output::Output;

/// Distribui os argumentos interpretados.
pub fn run(args: &Args) -> Output {
    match args.command.as_deref() {
        None => Output::text(Args::command().render_long_help().to_string()),
        Some("help") => help(args),
        Some("version") => Output::text(br_validators::VERSION),
        Some(command) if commands::platform::recognizes(command) => {
            commands::platform::run(command, args)
        }
        Some(command) if commands::data::recognizes(command, args) => {
            commands::data::run(command, args)
        }
        Some(command) if commands::document::recognizes(command) => {
            commands::document::run(command, args)
        }
        Some(command) => Output::usage(format!("Unknown command: {command}")),
    }
}

fn help(args: &Args) -> Output {
    let Some(command) = args.args.first().map(String::as_str) else {
        return Output::text(Args::command().render_long_help().to_string());
    };
    if commands::document::recognizes(command) {
        let mut actions =
            commands::document::actions(commands::document::canonical(command)).join(" | ");
        if command == "cep" {
            actions.push_str(" | faixa | online");
            return Output::text(format!(
                "Usage: br-validators {command} <{actions}> [value] [options]\n\nActions: {actions}\nOnline option: --endpoint <template with {{cep}}>"
            ));
        }
        return Output::text(format!(
            "Usage: br-validators {command} <{actions}> [value] [options]\n\nActions: {actions}"
        ));
    }
    if let Some(actions) = commands::data::help_actions(command) {
        return Output::text(format!(
            "Usage: br-validators {command} <{actions}> [value] [options]\n\nActions: {actions}"
        ));
    }
    let usage = match command {
        "list" => "Usage: br-validators list".to_owned(),
        "detect" => "Usage: br-validators detect [value]".to_owned(),
        "sanitize" | "mask" => {
            format!("Usage: br-validators {command} <type> [value] [options]")
        }
        "compare" | "diff" => {
            format!("Usage: br-validators {command} <type> <valueA> [valueB...]")
        }
        "batch" => format!("Usage: br-validators {command} <type> [options]"),
        "generate" => format!("Usage: br-validators {command} <type> [options]"),
        "version" => "Usage: br-validators version".to_owned(),
        _ => return Output::usage(format!("Unknown command: {command}")),
    };
    Output::text(usage)
}
