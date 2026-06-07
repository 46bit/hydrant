mod http_request;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "hydrant", about = "Synthetic data generator for testing data systems")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Synthetic HTTP request analytics
    #[command(subcommand)]
    HttpRequest(http_request::Command),
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Command::HttpRequest(command) => http_request::run(command),
    }
}
