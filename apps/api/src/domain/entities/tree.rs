use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::entities::changeset::{Hash, Mode};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TreeEntry {
    Dir { tree: Hash },
    File { blob: Hash, mode: Mode },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub id: Hash,
    pub entries: BTreeMap<String, TreeEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedRoot {
    pub changeset_id: Hash,
    pub root_tree: Hash,
}
