use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transactions", |table| {
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.string("notes").nullable();

            table.index(["category_id"]);
        })
        .await
}
