mod common;

use common::{POKEMON_FIELDS, graphql};
use laravel::testing::prelude::*;

fn pokemon_by_name() -> String {
    format!("query ($name: String!) {{ pokemonByName(name: $name) {{ {POKEMON_FIELDS} }} }}")
}

#[laravel::test]
async fn returns_the_same_pokemon_as_pokemon_by_id(app: Application) {
    let by_name = graphql(&app, &pokemon_by_name(), json!({ "name": "Bulbasaur" })).await;
    let by_id = graphql(
        &app,
        &format!("{{ pokemonById(id: 1) {{ {POKEMON_FIELDS} }} }}"),
        json!({}),
    )
    .await;

    assert!(by_name.get("errors").is_none(), "unexpected errors: {by_name}");
    assert_eq!(by_name["data"]["pokemonByName"]["id"], 1);
    assert_eq!(by_name["data"]["pokemonByName"], by_id["data"]["pokemonById"]);
}

#[laravel::test]
async fn returns_every_field_of_the_pokemon(app: Application) {
    let res = graphql(&app, &pokemon_by_name(), json!({ "name": "Venusaur" })).await;

    assert!(res.get("errors").is_none(), "unexpected errors: {res}");
    assert_eq!(
        res["data"]["pokemonByName"],
        json!({
            "id": 3,
            "name": "Venusaur",
            "category": "Seed",
            "entry": "The plant blooms when it is absorbing solar energy. It stays on the move to seek sunlight.",
            "generation": 1,
            "sprite": "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/3.png",
            "types": ["Grass", "Poison"],
            "immunities": [],
            "resistances": ["Electric", "Fairy", "Fighting", "Grass", "Water"],
            "weaknesses": ["Fire", "Flying", "Ice", "Psychic"],
            "abilities": [
                { "name": "Overgrow", "effect": "Powers up Grass-type moves in a pinch.", "isHidden": false },
                { "name": "Chlorophyll", "effect": "Raises SPEED in sunshine.", "isHidden": true },
            ],
            "baseStats": {
                "hp": 80,
                "attack": 82,
                "defense": 83,
                "specialAttack": 100,
                "specialDefense": 100,
                "speed": 80,
                "total": 525,
            },
            "evolution": {
                "from": { "id": "2", "name": "Ivysaur" },
                "to": null,
            },
            "measurement": { "height": r#"6' 07""#, "weight": "220.5 lbs." },
        }),
    );
}

#[laravel::test]
async fn returns_null_when_no_pokemon_has_the_name(app: Application) {
    let res = graphql(&app, &pokemon_by_name(), json!({ "name": "Agumon" })).await;

    assert_eq!(res, json!({ "data": { "pokemonByName": null } }));
}

#[laravel::test]
async fn matches_names_exactly(app: Application) {
    for name in ["bulbasaur", "BULBASAUR", " Bulbasaur", "Bulbasaur ", "Bulba"] {
        let res = graphql(&app, &pokemon_by_name(), json!({ "name": name })).await;

        assert_eq!(res, json!({ "data": { "pokemonByName": null } }), "name: {name:?}");
    }
}

#[laravel::test]
async fn returns_null_for_an_empty_name(app: Application) {
    let res = graphql(&app, &pokemon_by_name(), json!({ "name": "" })).await;

    assert_eq!(res, json!({ "data": { "pokemonByName": null } }));
}

#[laravel::test]
async fn returns_null_with_a_masked_error_when_required_data_is_missing(app: Application) {
    let res = graphql(&app, &pokemon_by_name(), json!({ "name": "Incomplete" })).await;

    assert!(res["data"]["pokemonByName"].is_null(), "unexpected response: {res}");
    assert_eq!(
        res["errors"].as_array().map(Vec::len),
        Some(1),
        "unexpected errors: {res}"
    );
    assert_eq!(res["errors"][0]["message"], "Unexpected error.");
    assert_eq!(res["errors"][0]["path"], json!(["pokemonByName", "category"]));
}

#[laravel::test]
async fn rejects_a_missing_name_argument(app: Application) {
    let res = graphql(&app, "{ pokemonByName { id } }", json!({})).await;

    assert!(res["data"].is_null());
    assert!(
        res["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains(r#"argument "name""#) && message.contains("is required")),
        "unexpected response: {res}",
    );
}

#[laravel::test]
async fn rejects_a_non_string_name(app: Application) {
    let res = graphql(&app, "{ pokemonByName(name: 1) { id } }", json!({})).await;

    assert!(res["data"].is_null());
    assert!(
        res["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains(r#"Invalid value for argument "name""#)),
        "unexpected response: {res}",
    );
}

#[laravel::test]
async fn rejects_a_null_name(app: Application) {
    let res = graphql(&app, &pokemon_by_name(), json!({ "name": null })).await;

    assert!(res["data"].is_null(), "unexpected response: {res}");
    assert!(
        res["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains("name")),
        "unexpected response: {res}",
    );
}
