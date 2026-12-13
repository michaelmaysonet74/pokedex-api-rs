use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pokemon", |table| {
            table.id();
            table.text("name");
            table.text("category").nullable();
            table.text("entry").nullable();
            table.integer("generation").nullable();
            table.text("sprite").nullable();
            table.jsonb("types").nullable();
            table.jsonb("immunities").nullable();
            table.jsonb("resistances").nullable();
            table.jsonb("weaknesses").nullable();
        })
        .await
}
