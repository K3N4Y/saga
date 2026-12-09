use std::path::PathBuf;

use clap::Args;

#[derive(Args)]
pub struct CreateArgs {
    pub name: Option<String>,
    #[arg(long, conflicts_with = "private")]
    pub public: bool,
    #[arg(long)]
    pub private: bool,
    #[arg(long, default_value = ".")]
    pub source: PathBuf,
}

pub fn run(_args: CreateArgs) -> anyhow::Result<()> {
    todo!()
}
