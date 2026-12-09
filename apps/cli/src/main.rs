use clap::Parser;
use mi_cli::cli::Cli;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    mi_cli::commands::run(cli)
}
