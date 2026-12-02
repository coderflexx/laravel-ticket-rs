use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("label_ticket", |table| {
            table.foreign_id("label_id").constrained().cascade_on_delete();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();

            table.unique(["label_id", "ticket_id"]);
        })
        .await
}
