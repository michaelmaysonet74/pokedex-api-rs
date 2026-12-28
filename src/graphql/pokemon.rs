use async_graphql::{Context, ID, Object, PathSegment, Result, ServerError, SimpleObject};
use serde_json::Value;

use crate::models::{Ability, BaseStats, EvolutionChain, EvolutionNode, Measurement, Pokemon};

#[derive(Default)]
pub struct PokemonQuery;

#[Object]
impl PokemonQuery {
    async fn pokemon_by_id(
        &self,
        ctx: &Context<'_>,
        id: i32,
    ) -> Result<Option<PokemonObject>> {
        let pokemon = Pokemon::query()
            .scope(Pokemon::with_details)
            .find(i64::from(id))
            .await?;

        Ok(pokemon.and_then(|pokemon| complete(ctx, PokemonObject(pokemon))))
    }

    async fn pokemon_by_name(
        &self,
        ctx: &Context<'_>,
        name: String,
    ) -> Result<Option<PokemonObject>> {
        let pokemon = Pokemon::query()
            .scope(Pokemon::with_details)
            .filter(Pokemon::name.eq(name))
            .first()
            .await?;

        Ok(pokemon.and_then(|pokemon| complete(ctx, PokemonObject(pokemon))))
    }
}

/// Nulls a Pokémon that has no data for a selected non-null field. GraphQL propagates that null to
/// the nearest nullable parent, but async-graphql would instead return the Pokémon without the
/// field. Like Yoga, only the first missing field is reported.
fn complete(
    ctx: &Context<'_>,
    pokemon: PokemonObject,
) -> Option<PokemonObject> {
    let Some(field) = ctx
        .field()
        .selection_set()
        .find(|field| pokemon.is_missing(field.name()))
    else {
        return Some(pokemon);
    };

    let message = format!("Pokémon {} has no {}.", pokemon.0.id, field.name());
    let mut error = ctx.set_error_path(ServerError::new(message, None));
    error
        .path
        .push(PathSegment::Field(field.alias().unwrap_or(field.name()).to_string()));
    ctx.add_error(error);

    None
}

// `#[model]` already defines `Pokemon::name`, `Pokemon::types`, ... so `#[Object]` resolvers on
// `Pokemon` itself would clash.
pub struct PokemonObject(Pokemon);

/// Columns the database allows to be null are non-null in the schema, so missing data is an error.
fn required<T>(
    value: Option<T>,
    field: &str,
) -> Result<T> {
    value.ok_or_else(|| format!("Cannot return null for non-nullable field Pokemon.{field}.").into())
}

impl PokemonObject {
    fn is_missing(
        &self,
        field: &str,
    ) -> bool {
        let pokemon = &self.0;
        match field {
            "baseStats" => pokemon.base_stats.is_none(),
            "category" => pokemon.category.is_none(),
            "entry" => pokemon.entry.is_none(),
            "evolution" => pokemon.evolution_chain.is_none(),
            "generation" => pokemon.generation.is_none(),
            "measurement" => pokemon.measurement.is_none(),
            "sprite" => pokemon.sprite.is_none(),
            "types" => pokemon.types.is_none(),
            "immunities" => pokemon.immunities.is_none(),
            "resistances" => pokemon.resistances.is_none(),
            "weaknesses" => pokemon.weaknesses.is_none(),
            _ => false,
        }
    }
}

#[Object(name = "Pokemon")]
impl PokemonObject {
    async fn id(&self) -> Result<i32> {
        Ok(i32::try_from(self.0.id)?)
    }

    async fn name(&self) -> &str {
        &self.0.name
    }

    async fn abilities(&self) -> Vec<AbilityObject> {
        self.0.abilities.iter().map(AbilityObject::from).collect()
    }

    async fn base_stats(&self) -> Result<BaseStatsObject> {
        required(self.0.base_stats.as_ref(), "baseStats").map(BaseStatsObject::from)
    }

    async fn category(&self) -> Result<&str> {
        required(self.0.category.as_deref(), "category")
    }

    async fn entry(&self) -> Result<&str> {
        required(self.0.entry.as_deref(), "entry")
    }

    async fn evolution(&self) -> Result<EvolutionChainObject> {
        EvolutionChainObject::try_from(required(self.0.evolution_chain.as_ref(), "evolution")?)
    }

    async fn generation(&self) -> Result<i32> {
        required(self.0.generation, "generation")
    }

    async fn measurement(&self) -> Result<MeasurementObject> {
        required(self.0.measurement.as_ref(), "measurement").map(MeasurementObject::from)
    }

    async fn sprite(&self) -> Result<&str> {
        required(self.0.sprite.as_deref(), "sprite")
    }

    async fn types(&self) -> Result<&[String]> {
        required(self.0.types.as_ref(), "types").map(|types| types.0.as_slice())
    }

    async fn immunities(&self) -> Result<&[String]> {
        required(self.0.immunities.as_ref(), "immunities").map(|types| types.0.as_slice())
    }

    async fn resistances(&self) -> Result<&[String]> {
        required(self.0.resistances.as_ref(), "resistances").map(|types| types.0.as_slice())
    }

    async fn weaknesses(&self) -> Result<&[String]> {
        required(self.0.weaknesses.as_ref(), "weaknesses").map(|types| types.0.as_slice())
    }
}

#[derive(SimpleObject)]
#[graphql(name = "Ability")]
pub struct AbilityObject {
    name: String,
    effect: Option<String>,
    is_hidden: bool,
}

impl From<&Ability> for AbilityObject {
    fn from(ability: &Ability) -> Self {
        Self {
            name: ability.name.clone(),
            effect: ability.effect.clone(),
            is_hidden: ability.is_hidden,
        }
    }
}

#[derive(SimpleObject)]
#[graphql(name = "BaseStats")]
pub struct BaseStatsObject {
    hp: i32,
    attack: i32,
    defense: i32,
    special_attack: i32,
    special_defense: i32,
    speed: i32,
    total: i32,
}

impl From<&BaseStats> for BaseStatsObject {
    fn from(stats: &BaseStats) -> Self {
        Self {
            hp: stats.hp,
            attack: stats.attack,
            defense: stats.defense,
            special_attack: stats.special_attack,
            special_defense: stats.special_defense,
            speed: stats.speed,
            total: stats.hp + stats.attack + stats.defense + stats.special_attack + stats.special_defense + stats.speed,
        }
    }
}

#[derive(SimpleObject)]
#[graphql(name = "EvolutionChain")]
pub struct EvolutionChainObject {
    from: Option<EvolutionObject>,
    to: Option<Vec<EvolutionObject>>,
}

impl TryFrom<&EvolutionChain> for EvolutionChainObject {
    type Error = async_graphql::Error;

    // First stages store an empty object in `from`, and final stages an empty `to`.
    fn try_from(chain: &EvolutionChain) -> Result<Self> {
        let from = match &chain.from {
            None => None,
            Some(Value::Object(fields)) if fields.is_empty() => None,
            Some(from) => Some(EvolutionObject::from(&serde_json::from_value::<EvolutionNode>(
                from.clone(),
            )?)),
        };
        let to = chain
            .to
            .as_ref()
            .filter(|to| !to.0.is_empty())
            .map(|to| to.0.iter().map(EvolutionObject::from).collect());

        Ok(Self { from, to })
    }
}

#[derive(SimpleObject)]
#[graphql(name = "Evolution")]
pub struct EvolutionObject {
    id: ID,
    name: String,
}

impl From<&EvolutionNode> for EvolutionObject {
    fn from(node: &EvolutionNode) -> Self {
        Self {
            id: ID(node.id.clone()),
            name: node.name.clone(),
        }
    }
}

#[derive(SimpleObject)]
#[graphql(name = "Measurement")]
pub struct MeasurementObject {
    height: String,
    weight: String,
}

impl From<&Measurement> for MeasurementObject {
    fn from(measurement: &Measurement) -> Self {
        Self {
            height: measurement.height.clone(),
            weight: measurement.weight.clone(),
        }
    }
}
