//! Admit explicit presentation only when a handler consumes it, before connecting.
//! Raw attach/log streams keep their contract by refusing data-format selection.

use crate::{
    args::{
        Cli, Command, ConversationCommand, NodeCommand, ScheduleCommand, SessionCommand,
        UsageCommand, parity::Presentation,
    },
    error::CliError,
};

pub(crate) fn check(cli: &Cli) -> Result<(), CliError> {
    let Some(requested) = cli.output.requested() else {
        return Ok(());
    };
    // Models and plugins (ADR 0115) print their answers in every format.
    if matches!(cli.command, Command::Models | Command::Plugin { .. }) {
        return Ok(());
    }
    // Compare already owns its JSON switch. It must continue to work without
    // enabling other output formats that its handler does not consume.
    if let Command::Session {
        command: SessionCommand::Conversation(ConversationCommand::Compare(args)),
    } = &cli.command
        && args.json
        && requested == Presentation::Json
    {
        return Ok(());
    }
    // Diagnostics owns its JSON switch too (protocol 24): its handler writes
    // the validated report itself, so JSON is the one format it admits.
    if let Command::Node {
        command: NodeCommand::Diagnostics { json: true },
    } = &cli.command
        && requested == Presentation::Json
    {
        return Ok(());
    }
    if matches!(
        cli.command,
        Command::Usage {
            command: UsageCommand::Report(_)
        } | Command::Schedule {
            command: ScheduleCommand::Runs { .. }
        }
    ) && requested == Presentation::Json
    {
        return Ok(());
    }
    Err(CliError::UnsupportedPresentation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};
    #[test]
    fn shared_output_root_graph_and_command_admission() {
        Cli::command().debug_assert();
        for args in [
            vec!["vessel", "status"],
            vec!["vessel", "sessions"],
            vec!["vessel", "status", "--no-color"],
            vec!["vessel", "models", "--json"],
            vec!["vessel", "models", "--format", " YAML "],
            vec!["vessel", "models", "--quiet"],
            vec!["vessel", "models", "--no-headers"],
            vec!["vessel", "usage", "ls", "--json"],
            vec!["vessel", "schedule", "runs", "nightly", "--json"],
            vec!["vessel", "schedule", "logs", "nightly", "-o", "json"],
            vec![
                "vessel",
                "usage",
                "inspect",
                "codex-usage-source:a83f01",
                "-o",
                "json",
            ],
        ] {
            let cli = Cli::try_parse_from(args).unwrap();
            assert!(check(&cli).is_ok());
        }
        let diagnostics = Cli::try_parse_from(["vessel", "node", "diagnostics", "--json"]).unwrap();
        assert!(check(&diagnostics).is_ok());
        for args in [
            vec!["vessel", "node", "diagnostics", "-o", "yaml"],
            vec!["vessel", "sessions", "--json"],
            vec!["vessel", "status", "--quiet"],
            vec!["vessel", "status", "-o", "table"],
            vec!["vessel", "log", "abcd", "--json"],
            vec!["vessel", "usage", "machine", "--json"],
            vec!["vessel", "usage", "ls", "-o", "yaml"],
            vec!["vessel", "schedule", "runs", "nightly", "-o", "yaml"],
            vec!["vessel", "schedule", "list", "--json"],
        ] {
            let cli = Cli::try_parse_from(args).unwrap();
            assert!(matches!(
                check(&cli),
                Err(CliError::UnsupportedPresentation)
            ));
        }
        let compare = [
            "vessel",
            "session",
            "compare",
            "--project",
            "00000000-0000-0000-0000-000000000001",
            "--base",
            "main",
            "--targets",
            "unused.json",
            "--json",
        ];
        let cli = Cli::try_parse_from(compare).unwrap();
        assert!(
            matches!(cli.command, Command::Session { command: SessionCommand::Conversation(ConversationCommand::Compare(ref args)) } if args.json)
        );
        assert!(check(&cli).is_ok());
    }
    #[tokio::test]
    async fn shared_output_refusal_precedes_even_connection_parsing() {
        let cli = Cli::try_parse_from(["vessel", "--node", "ws://[", "status", "--json"]).unwrap();
        assert!(matches!(
            crate::commands::run(cli).await,
            Err(CliError::UnsupportedPresentation)
        ));
    }
}
