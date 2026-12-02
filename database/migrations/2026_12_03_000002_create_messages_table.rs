use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("messages", |table| {
            table.id();
            table.foreign_id("user_id").index();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();
            table.text("message");
            table.timestamps();
        })
        .await
}
