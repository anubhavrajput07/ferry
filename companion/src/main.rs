//! Ferry desktop companion.
//!
//! Today this is a command-line scanner: it finds your installed Steam games
//! and reports which ones Ferry could run on iPhone. The guided desktop app,
//! iPhone install and save sync are built on top of it (see ROADMAP.md).

mod engine;
mod steam;
mod vdf;

use clap::{Parser, Subcommand};
use engine::{Detection, Support};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ferry",
    version,
    about = "Play the PC games you already own on your iPhone"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Find installed Steam games and check which ones Ferry can run
    Scan {
        /// Steam install folder, if it's not in the usual place (repeatable)
        #[arg(long = "steam-dir")]
        steam_dirs: Vec<PathBuf>,
        /// Also list games whose engine Ferry can't support or doesn't recognize
        #[arg(long)]
        all: bool,
        /// Print rows ready to paste into a compatibility report
        #[arg(long, conflicts_with = "json")]
        markdown: bool,
        /// Print machine-readable JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Serialize)]
struct Row {
    appid: String,
    name: String,
    engine: &'static str,
    support: Support,
    evidence: String,
    size_mb: u64,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::Scan {
            steam_dirs,
            all,
            markdown,
            json,
        } => scan(steam_dirs, all, markdown, json),
    }
}

fn scan(steam_dirs: Vec<PathBuf>, all: bool, markdown: bool, json: bool) {
    let roots = if steam_dirs.is_empty() {
        steam::default_steam_roots()
    } else {
        steam_dirs
    };
    let games = steam::all_games(&roots);
    if games.is_empty() {
        eprintln!(
            "No Steam games found. If Steam is installed somewhere unusual, pass --steam-dir <path>."
        );
        std::process::exit(1);
    }

    let mut rows: Vec<Row> = games
        .into_iter()
        .map(|g| {
            let Detection { engine, evidence } = engine::detect(&g.install_dir);
            Row {
                appid: g.appid,
                name: g.name,
                engine: engine.label(),
                support: engine.support(),
                evidence,
                size_mb: g.size_bytes / 1_000_000,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        a.support
            .cmp(&b.support)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let total = rows.len();
    // Unrecognized engines are almost always in-house native engines (RAGE,
    // REDengine, ...), so they're hidden with the unsupported ones by default.
    let runnable = |r: &Row| r.support < Support::Unsupported;
    let hidden = rows.iter().filter(|r| !runnable(r)).count();
    if !all && !json {
        rows.retain(runnable);
    }

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&rows).expect("rows serialize")
        );
    } else if markdown {
        println!("| Game | App ID | Engine | Ferry support | Evidence |");
        println!("|---|---|---|---|---|");
        for r in &rows {
            println!(
                "| {} | {} | {} | {} | `{}` |",
                r.name,
                r.appid,
                r.engine,
                r.support.label(),
                r.evidence
            );
        }
    } else {
        print_table(&rows);
        println!();
        println!("{total} games scanned.");
        if !all && hidden > 0 {
            println!(
                "{hidden} use engines Ferry can't run on iPhone (Unity, Unreal, in-house). Show them with --all."
            );
        }
        println!(
            "Help test: run `ferry scan --all --markdown` and paste the output into a Game report issue."
        );
    }
}

fn print_table(rows: &[Row]) {
    let name_w = rows
        .iter()
        .map(|r| r.name.chars().count())
        .max()
        .unwrap_or(4)
        .clamp(4, 40);
    let engine_w = rows
        .iter()
        .map(|r| r.engine.chars().count())
        .max()
        .unwrap_or(6)
        .max(6);
    println!(
        "{:<name_w$}  {:<engine_w$}  {:<14}  {:>8}",
        "GAME", "ENGINE", "FERRY", "SIZE MB"
    );
    for r in rows {
        let name: String = r.name.chars().take(name_w).collect();
        println!(
            "{:<name_w$}  {:<engine_w$}  {:<14}  {:>8}",
            name,
            r.engine,
            r.support.label(),
            r.size_mb
        );
    }
}
