use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("kind");
            table.string("color").length(7);
            table.timestamps();

            table.unique(["user_id", "name"]);
        })
        .await
}
