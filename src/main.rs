mod action;
mod app;
mod cli;
mod common;
mod components;
mod config;
mod event;
mod file;
mod layout;
mod parser;
mod util;

use anyhow::{Error, Ok};
use app::{Global, event, handle_error, init, render};
use common::state::AppState;
use rat_salsa::poll::{PollCrossterm, PollRendered};
use rat_salsa::{RunConfig, run_tui};
use rat_theme4::create_salsa_theme;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Error> {
    setup_logging()?;
    let cli = cli::Cli::new();

    let theme = create_salsa_theme("Imperial Shell");
    let mut global = Global::new(theme);
    let mut state = AppState::default();

    run_tui(
        init,
        render,
        event,
        handle_error,
        &mut global,
        &mut state,
        RunConfig::default()?
            .poll(PollCrossterm) //
            .poll(PollRendered),
    )?;

    Ok(())
}

fn setup_logging() -> Result<(), Error> {
    let log_path = PathBuf::from("../..");
    let log_file = log_path.join("log.log");
    _ = fs::remove_file(&log_file);
    fern::Dispatch::new()
        .format(|out, message, _record| {
            out.finish(format_args!("{}", message)) //
        })
        .level(log::LevelFilter::Debug)
        .chain(fern::log_file(&log_file)?)
        .apply()?;
    Ok(())
}
