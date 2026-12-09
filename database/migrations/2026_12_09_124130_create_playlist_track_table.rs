use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("playlist_track", |table| {
            table.id();
            table.foreign_id("playlist_id").constrained().cascade_on_delete();
            table.foreign_id("track_id").constrained().cascade_on_delete();
            table.unique(["playlist_id", "track_id"]);
        })
        .await
}