use clap::{Parser, arg};
use tracing::Level;

mod day1;
mod day2;

#[derive(Parser)]
struct Cli {
    #[arg(short)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse();
    let level = if cli.verbose {
        Level::DEBUG
    } else {
        Level::INFO
    };
    tracing_subscriber::fmt().with_max_level(level).init();

    day1::run();
    day2::run();
}
