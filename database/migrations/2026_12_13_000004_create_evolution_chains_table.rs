use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("evolution_chains", |table| {
            table.id();
            table.foreign_id("pokemon_id").unique().references("pokemon");
            table.jsonb("from").nullable();
            table.jsonb("to").nullable();
        })
        .await
}
