use crate::time_log;
use poise::serenity_prelude as serenity;
use serenity::model::id::{GuildId, RoleId, UserId};
use tokio_postgres::{Client, Row};

pub async fn get_user_level(client: &Client, discord_id: UserId, guild_id: GuildId) -> [i32; 2] {
    let d_id: String = discord_id.to_string();
    let g_id: String = guild_id.to_string();

    let query = client
        .query_one(
            "SELECT level, experience FROM leveling WHERE discordid = ($1) AND guildid = ($2)",
            &[&d_id, &g_id],
        )
        .await;

    match query {
        Ok(row) => {
            let level: i32 = row.get("level");
            let experience: i32 = row.get("experience");
            return [level, experience];
        }
        Err(_) => {
            // User doesn't exist, create them
            create_user(client, discord_id, guild_id).await;

            // Try again
            let query = client
                .query_one(
                    "SELECT level, experience FROM leveling WHERE discordid = $1 AND guildid = $2",
                    &[&d_id, &g_id],
                )
                .await
                .expect("Failed to get user level after creating user");

            let level: i32 = query.get("level");
            let experience: i32 = query.get("experience");
            return [level, experience];
        }
    }
}

pub async fn create_user(client: &Client, discord_id: UserId, guild_id: GuildId) {
    let d_id: String = discord_id.to_string();
    let g_id: String = guild_id.to_string();

    client
        .execute(
            "INSERT INTO leveling (discordid, guildid) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &[&d_id, &g_id],
        )
        .await
        .expect("Error inserting new User. Did on conflict fail? ");
}

pub async fn update_user(
    client: &Client,
    new_level: i32,
    new_experience: i32,
    discord_id: UserId,
    guild_id: GuildId,
) {
    let d_id = discord_id.to_string();
    let g_id = guild_id.to_string();

    client
        .execute("UPDATE leveling SET level = ($1), experience = ($2) WHERE discordid = ($3) AND guildid = ($4)", &[
            &new_level, &new_experience, &d_id, &g_id
        ])
        .await
        .expect("Error updating user leveling stats.");
}

pub async fn level_reset(client: &Client, discord_id: UserId, guild_id: GuildId) -> Row {
    let d_id: String = discord_id.to_string();
    let g_id: String = guild_id.to_string();

    let data = client
        .query_one("UPDATE leveling SET level = 0, experience = 0 WHERE discordid = ($1) AND guildid = ($2) RETURNING level, experience", &[
            &d_id, &g_id
        ])
        .await
        .expect("Error updating user leveling stats.");

    return data;
}

pub async fn leveled_role_set(client: &Client, guild_id: GuildId, role_id: RoleId, level: i32) {
    let r_id: String = role_id.to_string();
    let g_id: String = guild_id.to_string();

    client
        .execute("INSERT INTO leveledRole (guildid, roleid, level) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING", &[
            &g_id, &r_id, &level])
        .await
        .expect("Error creating new leveledRole");
}

pub async fn level_role_remove(
    client: &Client,
    guild_id: GuildId,
    role_id: RoleId,
) -> Result<u64, tokio_postgres::Error> {
    let r_id: String = role_id.to_string();
    let g_id: String = guild_id.to_string();

    let rows_affected = client
        .execute(
            "DELETE FROM leveledRole WHERE roleid = ($1) AND guildid = ($2)",
            &[&r_id, &g_id],
        )
        .await
        .expect("Error deleting leveledRole");

    Ok(rows_affected)
}

pub async fn role_give(client: &Client, guild_id: GuildId, discord_id: UserId) -> Option<String> {
    let d_id: String = discord_id.to_string();
    let g_id: String = guild_id.to_string();

    let user_level = match client
        .query_one(
            "SELECT level FROM leveling WHERE guildid = $1 AND discordid = $2",
            &[&g_id, &d_id],
        )
        .await
    {
        Ok(row) => row.get::<_, i32>("level"),
        Err(err) => {
            eprintln!("[{}] {}", time_log(), err);
            return None;
        }
    };

    let roles = match client
        .query(
            "SELECT roleid, level FROM leveledRole WHERE guildid = $1 AND level >= $2",
            &[&g_id, &user_level],
        )
        .await
    {
        Ok(roles) => roles,
        Err(err) => {
            eprintln!("[{}] {}", time_log(), err);
            return None;
        }
    };

    for role in roles {
        let level: i32 = role.get("level");
        let roleid: String = role.get("roleid");

        if level == user_level {
            return Some(roleid);
        };
    }

    None
}

pub async fn remove_role(
    client: &Client,
    guild_id: GuildId,
    user_roles: Vec<RoleId>,
) -> Option<Vec<RoleId>> {
    let g_id: String = guild_id.to_string();

    let roles = match client
        .query(
            "SELECT roleid FROM leveledRole WHERE guildid = ($1)",
            &[&g_id],
        )
        .await
    {
        Ok(roles) => roles,
        Err(err) => {
            eprintln!("[{}] {}", time_log(), err);
            return None;
        }
    };

    let mut forbidden_roles: Vec<RoleId> = Vec::new();

    for role in user_roles {
        for guild_role in &roles {
            let guild_role_id: String = guild_role.get("roleid");

            let guild_role =
                serenity::RoleId::new(guild_role_id.parse::<u64>().expect("Couldnt parse role."));

            if guild_role == role {
                forbidden_roles.push(role);
            }
        }
    }

    return Some(forbidden_roles);
}
