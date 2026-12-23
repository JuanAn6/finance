use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transactions", |table| {
            table.id();
            table.foreign_id("account_id").constrained().cascade_on_delete();
            table.foreign_id("import_id").nullable().constrained().cascade_on_delete();
            table.date("booked_on");
            table.string("description").length(500);
            table.decimal("amount", 14, 2);
            table.decimal("balance", 14, 2).nullable();
            table.integer("occurrence");
            table.timestamps();

            table
                .unique(["account_id", "booked_on", "amount", "description", "occurrence"])
                .name("transactions_movement_unique");
            table.index(["import_id"]);
        })
        .await
}
