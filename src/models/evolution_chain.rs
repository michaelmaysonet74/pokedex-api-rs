use laravel::db::{self, Json};
use laravel::model::model;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct EvolutionNode {
    pub id: String,
    pub name: String,
}

#[model]
pub struct EvolutionChain {
    pub id: i64,
    pub pokemon_id: i64,
    // First stages store an empty object rather than null, which `EvolutionNode` can't decode.
    pub from: Option<serde_json::Value>,
    pub to: Option<Json<Vec<EvolutionNode>>>,
}
