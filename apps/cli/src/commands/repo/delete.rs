use clap::Args;

#[derive(Args)]
pub struct DeleteArgs {
    pub name: String,
}

pub fn run(_args: DeleteArgs) -> anyhow::Result<()> {
    todo!()
}
