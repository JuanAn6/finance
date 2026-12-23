use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transactions", |table| {
            table.json("imported_as").nullable();
        })
        .await?;

    // Until now an imported movement could not be edited, so it still is as the file had it...
    tx.query(
        "update transactions set imported_as = json_build_object(
            'booked_on', booked_on,
            'description', description,
            'amount', amount::text,
            'balance', balance::text,
            'occurrence', occurrence
        ) where import_id is not null",
    )
    .update()
    .await?;

    Ok(())
}
