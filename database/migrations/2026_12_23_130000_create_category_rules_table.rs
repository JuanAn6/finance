use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("category_rules", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("pattern");
            table.integer("position");
            table.timestamps();

            table.unique(["user_id", "pattern"]);
            table.index(["category_id"]);
        })
        .await?;

    tx.schema()
        .alter("transactions", |table| {
            table.string("category_source").nullable();
        })
        .await?;

    // Until now every category was chosen by hand...
    tx.query("update transactions set category_source = 'manual' where category_id is not null")
        .update()
        .await?;

    Ok(())
}
