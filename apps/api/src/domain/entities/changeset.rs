use serde::{Deserialize, Serialize};

pub type Hash = [u8; 32];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Op {
    Add,
    Modify,
    Delete,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub op: Op,
    pub blob: Option<Hash>,
    pub mode: u32,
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
