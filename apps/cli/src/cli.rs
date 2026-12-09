use clap::{Parser, Subcommand};

use crate::commands::{auth::AuthCommand, repo::RepoCommand};

#[derive(Parser)]
#[command(name = "saga", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(subcommand)]
    Auth(AuthCommand),
    #[command(subcommand)]
    Repo(RepoCommand),
}
