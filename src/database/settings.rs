use serenity::model::id::GuildId;
use tokio_postgres::{Client, Row};

pub async fn guild_settings(client: &Client, guild_id: &GuildId) -> Row {
    let g_id = guild_id.to_string();

    return client
        .query_one("SELECT * FROM settings WHERE guildid = $1", &[&g_id])
        .await
        .expect("Expected Guild data. Couldn't find any. Is the Guild setup?");
}

pub async fn server_setup(client: &Client, guild_id: &GuildId) {
    let g_id = guild_id.to_string();

    client
        .execute(
            "INSERT INTO settings (guildid, bsubServer) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &[&g_id, &0],
        )
        .await
        .expect("Couldn't insert into settings.");
}

pub async fn set_log_channel(client: &Client, guild_id: &GuildId, log_id: String) {
    let g_id = guild_id.to_string();

    client
        .execute(
            "UPDATE settings SET modLog = $1 WHERE guildid = $2",
            &[&log_id, &g_id],
        )
        .await
        .expect("Couldn't insert into settings.");
}
