pub mod login;
pub mod logout;
pub mod refresh;
pub mod status;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum AuthCommand {
    Login(login::LoginArgs),
    Logout(logout::LogoutArgs),
    Refresh(refresh::RefreshArgs),
    Status(status::StatusArgs),
}

pub fn run(cmd: AuthCommand) -> anyhow::Result<()> {
    match cmd {
        AuthCommand::Login(args) => login::run(args),
        AuthCommand::Logout(args) => logout::run(args),
        AuthCommand::Refresh(args) => refresh::run(args),
        AuthCommand::Status(args) => status::run(args),
    }
}
