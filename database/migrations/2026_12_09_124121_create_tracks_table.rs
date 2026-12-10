use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tracks", |table| {
            table.id();
            table.string("title");
            table.string("artist_name");
            table.timestamps();
        })
        .await
}
