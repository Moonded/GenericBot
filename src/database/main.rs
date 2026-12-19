use std::fs;
use std::path::Path;
use tokio_postgres::Client;

pub async fn create_table(client: &Client) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("./src/sql/tables.sql");

    let tables = fs::read_to_string(path).expect("Should have been able to read the file");

    client
        .batch_execute(&tables)
        .await
        .expect("Failed to execute SQL statements");
}
