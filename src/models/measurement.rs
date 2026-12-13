use laravel::model::model;

#[model]
pub struct Measurement {
    pub id: i64,
    pub pokemon_id: i64,
    pub height: String,
    pub weight: String,
}
