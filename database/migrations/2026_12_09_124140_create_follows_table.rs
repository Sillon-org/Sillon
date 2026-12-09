use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("follows", |table| {
            table.id();
            table.foreign_id("follower_id");
            table.foreign(["follower_id"]).references("users", ["id"]).cascade_on_delete();
            table.foreign_id("followed_id");
            table.foreign(["followed_id"]).references("users", ["id"]).cascade_on_delete();
            table.timestamps();
        })
        .await
}