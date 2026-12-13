use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("abilities", |table| {
            table.id();
            table.foreign_id("pokemon_id").references("pokemon");
            table.text("name");
            table.text("effect").nullable();
            table.boolean("is_hidden");
        })
        .await
}
