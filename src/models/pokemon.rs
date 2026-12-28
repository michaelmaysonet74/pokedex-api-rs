use laravel::db::{self, Builder};
use laravel::model::{HasMany, HasOne, Relation, model};
use serde::{Deserialize, Serialize};

use crate::models::{Ability, BaseStats, EvolutionChain, Measurement};

#[model(table = "pokemon")]
pub struct Pokemon {
    pub id: i64,
    pub name: String,
    pub category: Option<String>,
    pub entry: Option<String>,
    pub generation: Option<i32>,
    pub sprite: Option<String>,
    pub types: Option<Types>,
    pub immunities: Option<Types>,
    pub resistances: Option<Types>,
    pub weaknesses: Option<Types>,

    #[has_many]
    pub abilities: HasMany<Ability>,
    #[has_one]
    pub base_stats: HasOne<Option<BaseStats>>,
    #[has_one]
    pub evolution_chain: HasOne<Option<EvolutionChain>>,
    #[has_one]
    pub measurement: HasOne<Option<Measurement>>,
}

impl Pokemon {
    /// Eager loads every relationship the GraphQL `Pokemon` type exposes.
    pub fn with_details(query: Builder<Pokemon>) -> Builder<Pokemon> {
        query.with((
            Pokemon::abilities.query(|abilities| abilities.order_by(Ability::id.asc())),
            Pokemon::base_stats,
            Pokemon::evolution_chain,
            Pokemon::measurement,
        ))
    }
}

/// Pokémon type names such as "Grass", stored as a JSON array.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(transparent)]
pub struct Types(pub Vec<String>);

impl<const N: usize> From<[&str; N]> for Types {
    fn from(names: [&str; N]) -> Self {
        Self(names.map(String::from).to_vec())
    }
}
