use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("measurements", |table| {
            table.id();
            table.foreign_id("pokemon_id").unique().references("pokemon");
            table.text("height");
            table.text("weight");
        })
        .await
}
