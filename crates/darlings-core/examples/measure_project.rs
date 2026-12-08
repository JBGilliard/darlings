//! Measures the speed of a project: open, overview, save and reorder.
//!
//! Usage: `cargo run --release -p darlings-core --example measure_project -- <folder>`
//!
//! The command changes the project. Run it on a generated project.

use std::env;
use std::process::ExitCode;
use std::time::Instant;

use darlings_core::{NodeKind, Session};

fn milliseconds(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn main() -> ExitCode {
    let Some(folder) = env::args().nth(1) else {
        eprintln!("usage: measure_project <folder>");
        return ExitCode::FAILURE;
    };
    let start = Instant::now();
    let mut session = match Session::open(&folder) {
        Ok(session) => session,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    println!("open: {:.0} ms", milliseconds(start));

    let start = Instant::now();
    let overview = session.overview();
    println!(
        "overview of {} nodes: {:.1} ms",
        overview.nodes.len(),
        milliseconds(start)
    );
    println!("manuscript words: {}", overview.totals.manuscript);

    let scenes: Vec<_> = overview
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Scene)
        .collect();
    let target = scenes[scenes.len() / 2];
    let mut text = session
        .scene(&target.id)
        .map(|scene| scene.body)
        .unwrap_or_default();
    text.push_str("One more line.\n");
    let start = Instant::now();
    let saved = session.save_scene(&target.id, &text);
    println!(
        "save of one scene: {:.1} ms ({})",
        milliseconds(start),
        saved.is_ok()
    );

    let first = scenes[0];
    let last = scenes[scenes.len() - 1];
    let start = Instant::now();
    let moved = session.move_node(&last.id, &first.parent, Some(0));
    let overview = session.overview();
    println!(
        "reorder and overview: {:.1} ms ({}, {} nodes)",
        milliseconds(start),
        moved.is_ok(),
        overview.nodes.len()
    );
    ExitCode::SUCCESS
}
