use desenrola::shared::infra::postgres::{self, testing::TestDatabase};

#[tokio::test]
async fn migrations_go_down_to_zero_and_up_again() {
    let database = TestDatabase::new().await;

    postgres::require_migrated(&database.pool).await.unwrap();
    postgres::reset(&database.pool).await.unwrap();
    assert!(
        postgres::status(&database.pool)
            .await
            .unwrap()
            .iter()
            .all(|(_, _, applied)| !applied)
    );
    postgres::migrate(&database.pool).await.unwrap();
    postgres::require_migrated(&database.pool).await.unwrap();

    database.drop().await;
}
