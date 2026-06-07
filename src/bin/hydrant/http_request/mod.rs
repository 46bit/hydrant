pub mod shapefile;
pub mod sse;
pub mod stdout;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Generate a shapefile defining the traffic distribution
    Shapefile(shapefile::Args),
    /// Stream synthetic HTTP request events over SSE
    Sse(sse::Args),
    /// Stream synthetic HTTP request events to stdout
    Stdout(stdout::Args),
}

pub fn run(command: Command) {
    match command {
        Command::Shapefile(args) => shapefile::run(args),
        Command::Sse(args) => sse::run(args),
        Command::Stdout(args) => stdout::run(args),
    }
}
