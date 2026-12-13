use laravel::db::seeder;

pub mod pokemon;

pub use pokemon::pokemon;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
