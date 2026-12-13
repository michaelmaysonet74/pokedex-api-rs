use laravel::model::model;

#[model(table = "base_stats")]
pub struct BaseStats {
    pub id: i64,
    pub pokemon_id: i64,
    pub hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub special_attack: i32,
    pub special_defense: i32,
    pub speed: i32,
}
