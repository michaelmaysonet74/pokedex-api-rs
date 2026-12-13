use laravel::db::{Json, seeder};
use laravel::model::row;
use serde_json::json;

use crate::models::{Ability, BaseStats, EvolutionChain, EvolutionNode, Measurement, Pokemon, Types};

/// A Pokémon with no abilities, base stats, evolution chain or measurements, to pin how the API
/// behaves when data is missing. Its ID is past every real Pokémon, so it sorts last in lists.
pub const INCOMPLETE_ID: i64 = 9999;

/// Test fixtures copied from production data: Bulbasaur's line (1-3), Chikorita (152), and one
/// incomplete Pokémon. Production data lives in Supabase, so this seeder only runs in tests.
#[seeder(without_events)]
pub async fn pokemon() -> laravel::Result<()> {
    Pokemon::insert(row!([
        Pokemon {
            id: 1,
            name: "Bulbasaur",
            category: "Seed",
            entry: "A strange seed was planted on its back at birth. The plant sprouts and grows with this POKéMON.",
            generation: 1,
            sprite: sprite(1),
            types: Types::from(["Grass", "Poison"]),
            immunities: Types::default(),
            resistances: Types::from(["Electric", "Fairy", "Fighting", "Grass", "Water"]),
            weaknesses: Types::from(["Fire", "Flying", "Ice", "Psychic"]),
        },
        Pokemon {
            id: 2,
            name: "Ivysaur",
            category: "Seed",
            entry: "When the bulb on its back grows large, it appears to lose the ability to stand on its hind legs.",
            generation: 1,
            sprite: sprite(2),
            types: Types::from(["Grass", "Poison"]),
            immunities: Types::default(),
            resistances: Types::from(["Electric", "Fairy", "Fighting", "Grass", "Water"]),
            weaknesses: Types::from(["Fire", "Flying", "Ice", "Psychic"]),
        },
        Pokemon {
            id: 3,
            name: "Venusaur",
            category: "Seed",
            entry: "The plant blooms when it is absorbing solar energy. It stays on the move to seek sunlight.",
            generation: 1,
            sprite: sprite(3),
            types: Types::from(["Grass", "Poison"]),
            immunities: Types::default(),
            resistances: Types::from(["Electric", "Fairy", "Fighting", "Grass", "Water"]),
            weaknesses: Types::from(["Fire", "Flying", "Ice", "Psychic"]),
        },
        Pokemon {
            id: 152,
            name: "Chikorita",
            category: "Leaf",
            entry: "A sweet aroma gently wafts from the leaf on its head. It is docile and loves to soak up the sun's rays.",
            generation: 2,
            sprite: sprite(152),
            types: Types::from(["Grass"]),
            immunities: Types::default(),
            resistances: Types::from(["Electric", "Grass", "Ground", "Water"]),
            weaknesses: Types::from(["Bug", "Fire", "Flying", "Ice", "Poison"]),
        },
    ]))
    .await?;

    Pokemon::insert(row!([Pokemon {
        id: INCOMPLETE_ID,
        name: "Incomplete"
    }]))
    .await?;

    let overgrow = "Powers up Grass-type moves in a pinch.";
    let chlorophyll = "Raises SPEED in sunshine.";
    let leaf_guard = "Prevents status problems in sunny weather.";

    Ability::insert(row!([
        Ability {
            pokemon_id: 1,
            name: "Overgrow",
            effect: overgrow,
            is_hidden: false
        },
        Ability {
            pokemon_id: 1,
            name: "Chlorophyll",
            effect: chlorophyll,
            is_hidden: true
        },
        Ability {
            pokemon_id: 2,
            name: "Overgrow",
            effect: overgrow,
            is_hidden: false
        },
        Ability {
            pokemon_id: 2,
            name: "Chlorophyll",
            effect: chlorophyll,
            is_hidden: true
        },
        Ability {
            pokemon_id: 3,
            name: "Overgrow",
            effect: overgrow,
            is_hidden: false
        },
        Ability {
            pokemon_id: 3,
            name: "Chlorophyll",
            effect: chlorophyll,
            is_hidden: true
        },
        Ability {
            pokemon_id: 152,
            name: "Overgrow",
            effect: overgrow,
            is_hidden: false
        },
        Ability {
            pokemon_id: 152,
            name: "Leaf Guard",
            effect: leaf_guard,
            is_hidden: true
        },
    ]))
    .await?;

    let stats = [
        (1, [45, 49, 49, 65, 65, 45]),
        (2, [60, 62, 63, 80, 80, 60]),
        (3, [80, 82, 83, 100, 100, 80]),
        (152, [45, 49, 65, 49, 65, 45]),
    ];

    BaseStats::insert(stats.map(
        |(pokemon_id, [hp, attack, defense, special_attack, special_defense, speed])| {
            row!(BaseStats {
                pokemon_id,
                hp,
                attack,
                defense,
                special_attack,
                special_defense,
                speed
            })
        },
    ))
    .await?;

    // First stages store an empty object in `from`; final stages an empty `to`.
    EvolutionChain::insert(row!([
        EvolutionChain {
            pokemon_id: 1,
            from: json!({}),
            to: evolutions(&[("2", "Ivysaur")])
        },
        EvolutionChain {
            pokemon_id: 2,
            from: json!({ "id": "1", "name": "Bulbasaur" }),
            to: evolutions(&[("3", "Venusaur")]),
        },
        EvolutionChain {
            pokemon_id: 3,
            from: json!({ "id": "2", "name": "Ivysaur" }),
            to: evolutions(&[])
        },
        EvolutionChain {
            pokemon_id: 152,
            from: json!({}),
            to: evolutions(&[("153", "Bayleef")])
        },
    ]))
    .await?;

    Measurement::insert(row!([
        Measurement {
            pokemon_id: 1,
            height: r#"2' 04""#,
            weight: "15.2 lbs."
        },
        Measurement {
            pokemon_id: 2,
            height: r#"3' 03""#,
            weight: "28.7 lbs."
        },
        Measurement {
            pokemon_id: 3,
            height: r#"6' 07""#,
            weight: "220.5 lbs."
        },
        Measurement {
            pokemon_id: 152,
            height: r#"2' 11""#,
            weight: "14.1 lbs."
        },
    ]))
    .await?;

    Ok(())
}

fn sprite(id: i64) -> String {
    format!("https://raw.githubusercontent.com/PokeAPI/sprites/master/sprites/pokemon/{id}.png")
}

fn evolutions(nodes: &[(&str, &str)]) -> Json<Vec<EvolutionNode>> {
    Json(
        nodes
            .iter()
            .map(|(id, name)| EvolutionNode {
                id: id.to_string(),
                name: name.to_string(),
            })
            .collect(),
    )
}
