use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("category_ticket", |table| {
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();

            table.unique(["category_id", "ticket_id"]);
        })
        .await
}
