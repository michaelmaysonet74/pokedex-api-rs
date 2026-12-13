// Each test file compiles this module on its own, and none uses every helper.
#![allow(dead_code)]

use laravel::testing::prelude::*;
use serde_json::Value;

/// Every field of `Pokemon`.
pub const POKEMON_FIELDS: &str = r#"
    id
    name
    category
    entry
    generation
    sprite
    types
    immunities
    resistances
    weaknesses
    abilities { name effect isHidden }
    baseStats { hp attack defense specialAttack specialDefense speed total }
    evolution { from { id name } to { id name } }
    measurement { height weight }
"#;

/// Sends a GraphQL request and returns the response body.
pub async fn graphql(
    app: &Application,
    query: &str,
    variables: Value,
) -> Value {
    app.post("/api/graphql")
        .json(json!({ "query": query, "variables": variables }))
        .await
        .json()
}
