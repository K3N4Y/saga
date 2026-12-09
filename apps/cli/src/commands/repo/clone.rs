use clap::Args;

#[derive(Args)]
pub struct CloneArgs {
    pub repo: String,
}

pub fn run(_args: CloneArgs) -> anyhow::Result<()> {
    todo!()
}
