use laravel::model::model;

#[model]
pub struct Ability {
    pub id: i64,
    pub pokemon_id: i64,
    pub name: String,
    pub effect: Option<String>,
    pub is_hidden: bool,
}
