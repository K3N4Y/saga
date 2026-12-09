pub mod clone;
pub mod create;
pub mod delete;
pub mod list;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum RepoCommand {
    Clone(clone::CloneArgs),
    Create(create::CreateArgs),
    Delete(delete::DeleteArgs),
    List(list::ListArgs),
}

pub fn run(cmd: RepoCommand) -> anyhow::Result<()> {
    match cmd {
        RepoCommand::Clone(args) => clone::run(args),
        RepoCommand::Create(args) => create::run(args),
        RepoCommand::Delete(args) => delete::run(args),
        RepoCommand::List(args) => list::run(args),
    }
}
