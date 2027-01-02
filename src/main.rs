#![warn(clippy::all, clippy::pedantic, rust_2018_idioms)]
#![allow(clippy::missing_errors_doc)]

use app::App;
use args::Args;
use clap::Parser;
use comms::Comms;
use spinners::{Spinner, Spinners};

mod app;
mod args;
mod color;
mod files;

pub mod comms;
#[cfg(debug_assertions)]
mod logs;
mod sorting;

#[macro_use]
extern crate tracing;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    // Do not bother initializing tracing if we are not in debug mode
    #[cfg(debug_assertions)]
    assert!(logs::init_tracing().is_ok(), "Failed to initialize tracing");

    std::panic::set_hook(Box::new(|info| {
        if let Err(e) = app::pre_exit() {
            eprintln!("{e}");
        }

        eprintln!("{info}");
    }));

    info!("Starting dirkill");

    let args = Args::parse();

    let comms = Comms::default();

    let app = App::new(args.color.into(), comms.clone());

    let sorting_task = app.sort_entries();

    let discovery_task = tokio::spawn(async move {
        args.get_files(&args.dir, &comms).await?;
        Ok::<(), anyhow::Error>(())
    });

    if app.run().await.is_err() {
        error!("Failed to run app");
    }

    let mut spinner = Spinner::new(Spinners::Dots, "Finishing up tasks...".into());

    discovery_task.abort();
    _ = discovery_task.await;
    sorting_task.abort();
    _ = sorting_task.await;

    spinner.stop_with_symbol("\x1b[32m🗸\x1b[0m");
}
