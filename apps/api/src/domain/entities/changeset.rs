use serde::{Deserialize, Serialize};

pub type Hash = [u8; 32];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "file_mode", rename_all = "lowercase")]
pub enum Mode {
    Regular,
    Executable,
    Symlink,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Op {
    Add { blob: Hash, mode: Mode },
    Modify { blob: Hash, mode: Mode },
    Delete,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    #[serde(flatten)]
    pub op: Op,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChangesetBody {
    pub parents: Vec<Hash>,
    pub author: String,
    pub message: String,
    pub timestamp: i64,
    pub changes: Vec<Change>,
}

pub struct Changeset {
    pub id: Hash,
    pub body: ChangesetBody,
}
