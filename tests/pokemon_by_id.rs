mod common;

use app::seeders::pokemon::INCOMPLETE_ID;
use common::{POKEMON_FIELDS, graphql};
use laravel::testing::prelude::*;

fn pokemon_by_id() -> String {
    format!("query ($id: Int!) {{ pokemonById(id: $id) {{ {POKEMON_FIELDS} }} }}")
}

#[laravel::test]
async fn returns_every_field_of_the_pokemon(app: Application) {
    let res = graphql(&app, &pokemon_by_id(), json!({ "id": 1 })).await;

    assert!(res.get("errors").is_none(), "unexpected errors: {res}");
    assert_eq!(
        res["data"]["pokemonById"],
        json!({
            "id": 1,
            "name": "Bulbasaur",
            "category": "Seed",
            "entry": "A strange seed was planted on its back at birth. The plant sprouts and grows with this POKéMON.",
            "generation": 1,
            "sprite": "https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/1.png",
            "types": ["Grass", "Poison"],
            "immunities": [],
            "resistances": ["Electric", "Fairy", "Fighting", "Grass", "Water"],
            "weaknesses": ["Fire", "Flying", "Ice", "Psychic"],
            "abilities": [
                { "name": "Overgrow", "effect": "Powers up Grass-type moves in a pinch.", "isHidden": false },
                { "name": "Chlorophyll", "effect": "Raises SPEED in sunshine.", "isHidden": true },
            ],
            "baseStats": {
                "hp": 45,
                "attack": 49,
                "defense": 49,
                "specialAttack": 65,
                "specialDefense": 65,
                "speed": 45,
                "total": 318,
            },
            "evolution": {
                "from": null,
                "to": [{ "id": "2", "name": "Ivysaur" }],
            },
            "measurement": { "height": r#"2' 04""#, "weight": "15.2 lbs." },
        }),
    );
}

#[laravel::test]
async fn returns_null_when_no_pokemon_has_the_id(app: Application) {
    let res = graphql(&app, &pokemon_by_id(), json!({ "id": 404 })).await;

    assert_eq!(res, json!({ "data": { "pokemonById": null } }));
}

#[laravel::test]
async fn computes_base_stats_total_as_the_sum_of_the_six_stats(app: Application) {
    let res = graphql(&app, "{ pokemonById(id: 3) { baseStats { total } } }", json!({})).await;

    assert_eq!(res["data"]["pokemonById"]["baseStats"]["total"], 525);
}

const EVOLUTION: &str = "evolution { from { id name } to { id name } }";

#[laravel::test]
async fn first_evolution_stage_has_a_null_from(app: Application) {
    let res = graphql(&app, &format!("{{ pokemonById(id: 1) {{ {EVOLUTION} }} }}"), json!({})).await;

    assert_eq!(
        res["data"]["pokemonById"]["evolution"],
        json!({ "from": null, "to": [{ "id": "2", "name": "Ivysaur" }] }),
    );
}

#[laravel::test]
async fn middle_evolution_stage_has_both_from_and_to(app: Application) {
    let res = graphql(&app, &format!("{{ pokemonById(id: 2) {{ {EVOLUTION} }} }}"), json!({})).await;

    assert_eq!(
        res["data"]["pokemonById"]["evolution"],
        json!({
            "from": { "id": "1", "name": "Bulbasaur" },
            "to": [{ "id": "3", "name": "Venusaur" }],
        }),
    );
}

#[laravel::test]
async fn final_evolution_stage_has_a_null_to(app: Application) {
    let res = graphql(&app, &format!("{{ pokemonById(id: 3) {{ {EVOLUTION} }} }}"), json!({})).await;

    assert_eq!(
        res["data"]["pokemonById"]["evolution"],
        json!({ "from": { "id": "2", "name": "Ivysaur" }, "to": null }),
    );
}

#[laravel::test]
async fn returns_abilities_in_insertion_order_including_hidden_ones(app: Application) {
    let res = graphql(
        &app,
        "{ pokemonById(id: 1) { abilities { name isHidden } } }",
        json!({}),
    )
    .await;

    assert_eq!(
        res["data"]["pokemonById"]["abilities"],
        json!([
            { "name": "Overgrow", "isHidden": false },
            { "name": "Chlorophyll", "isHidden": true },
        ]),
    );
}

// A row missing non-null fields makes the whole Pokémon null, because GraphQL propagates the null
// up to the nullable `pokemonById`. The real message is masked, as Yoga does in the TypeScript app.
#[laravel::test]
async fn returns_null_with_a_masked_error_when_required_data_is_missing(app: Application) {
    let res = graphql(&app, &pokemon_by_id(), json!({ "id": INCOMPLETE_ID })).await;

    assert!(res["data"]["pokemonById"].is_null(), "unexpected response: {res}");
    assert_eq!(
        res["errors"].as_array().map(Vec::len),
        Some(1),
        "unexpected errors: {res}"
    );
    assert_eq!(res["errors"][0]["message"], "Unexpected error.");
    assert_eq!(res["errors"][0]["path"], json!(["pokemonById", "category"]));
}

#[laravel::test]
async fn rejects_a_missing_id_argument(app: Application) {
    let res = graphql(&app, "{ pokemonById { id } }", json!({})).await;

    assert!(res["data"].is_null());
    assert!(
        res["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains(r#"argument "id""#) && message.contains("is required")),
        "unexpected response: {res}",
    );
}

#[laravel::test]
async fn rejects_a_non_integer_id(app: Application) {
    let res = graphql(&app, r#"{ pokemonById(id: "one") { id } }"#, json!({})).await;

    assert!(res["data"].is_null());
    assert!(
        res["errors"][0]["message"]
            .as_str()
            .is_some_and(|message| message.contains(r#"Invalid value for argument "id""#)),
        "unexpected response: {res}",
    );
}
