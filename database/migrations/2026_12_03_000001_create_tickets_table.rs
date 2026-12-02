use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tickets", |table| {
            table.id();
            table.uuid("uuid").nullable();
            table.foreign_id("user_id").index();
            table.string("title");
            table.string("message").nullable();
            table.string("priority").default("low");
            table.string("status").default("open");
            table.boolean("is_resolved").default(false);
            table.boolean("is_locked").default(false);
            table.foreign_id("assigned_to").nullable().index();
            table.timestamps();
        })
        .await
}
