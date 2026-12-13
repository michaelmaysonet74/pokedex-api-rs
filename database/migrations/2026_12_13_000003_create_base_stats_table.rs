use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("base_stats", |table| {
            table.id();
            table.foreign_id("pokemon_id").unique().references("pokemon");
            table.integer("hp");
            table.integer("attack");
            table.integer("defense");
            table.integer("special_attack");
            table.integer("special_defense");
            table.integer("speed");
        })
        .await
}
