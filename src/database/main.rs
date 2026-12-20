use tokio_postgres::Client;

pub async fn create_table(client: &Client) {
    let tables = include_str!("../sql/tables.sql");

    client
        .batch_execute(&tables)
        .await
        .expect("Failed to execute SQL statements");
}
