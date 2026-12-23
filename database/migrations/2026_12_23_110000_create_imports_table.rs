use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imports", |table| {
            table.id();
            table.foreign_id("account_id").constrained().cascade_on_delete();
            table.string("filename");
            table.text("contents").nullable();
            table.json("format");
            table.integer("transactions_count").default(0);
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.index(["account_id"]);
        })
        .await?;

    tx.schema()
        .alter("accounts", |table| {
            table.json("csv_format").nullable();
        })
        .await
}
