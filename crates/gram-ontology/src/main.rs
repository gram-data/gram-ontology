//! `gram ontology`: strict checks over `*.ontology.gram` files.
//!
//! The base tree is the tree-sitter-gram CST. This extension adds requirements on top of
//! valid gram and never produces a different tree. One run reports everything `gram lint`
//! reports plus the profile checks of RFC-001 §5.6.

mod checks;
mod frame;
mod model;
mod present;
mod profile;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use gram_diagnostics::{Diagnostic, FileResult, LintResult, Position, Range, Severity};
use gram_frame::{Profile, ProfileContext};

#[derive(Parser)]
#[command(
    name = "gram-ontology",
    version,
    about = "Checks for *.ontology.gram files"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check ontology files and report diagnostics
    Check {
        /// Files to check
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Output diagnostics as JSON (the same schema as `gram check --json`)
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check { files, json } => check(&files, json),
    }
}

fn check(files: &[PathBuf], json: bool) -> ExitCode {
    let mut results = Vec::new();
    for path in files {
        let diagnostics = match std::fs::read_to_string(path) {
            Ok(source) => check_source(path, &source),
            Err(e) => vec![checks::diagnostic(
                "io-error",
                format!("cannot read file: {e}"),
                Range {
                    start: Position {
                        line: 0,
                        character: 0,
                    },
                    end: Position {
                        line: 0,
                        character: 0,
                    },
                },
                Some("check that the path exists and can be read".into()),
            )],
        };
        results.push(FileResult {
            path: path.display().to_string(),
            diagnostics,
        });
    }

    let has_errors = results
        .iter()
        .flat_map(|f| &f.diagnostics)
        .any(|d| d.severity == Severity::Error);

    if json {
        let report = LintResult {
            schema_version: 1,
            tool: "gram-ontology".into(),
            files: results,
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("diagnostics serialize")
        );
    } else {
        for file in &results {
            for d in &file.diagnostics {
                println!(
                    "{}:{}:{}: {:?} [{}] {}",
                    file.path,
                    d.range.start.line + 1,
                    d.range.start.character + 1,
                    d.severity,
                    d.rule,
                    d.message
                );
                if let Some(help) = &d.help {
                    println!("  help: {help}");
                }
            }
        }
    }

    if has_errors {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

/// All checks for one file's source text.
fn check_source(path: &Path, source: &str) -> Vec<Diagnostic> {
    let lowering = frame::lower_file(source);
    let profile = profile::OntologyProfile::new(path, source, &lowering.frame);
    let ctx = ProfileContext::new(source, &lowering);
    let index = frame::LineIndex::new(source);
    let ontology = profile
        .check(&ctx)
        .iter()
        .map(|d| profile::public_diagnostic(d, &index))
        .collect();
    present::present(source, &lowering, profile.lookup(), ontology)
}
