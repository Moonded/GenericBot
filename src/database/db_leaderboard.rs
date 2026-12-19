use poise::serenity_prelude as serenity;
use serde::Serialize;
use serenity::User;
use serenity::model::id::GuildId;
use tokio_postgres::Client;

#[derive(Serialize)]
pub struct Leaderboard {
    pub discordid: String,
    pub level: i32,
    pub position: i64,
}

pub async fn get_top_ten(
    client: &Client,
    discord_user: Option<User>,
    guild_id: GuildId,
) -> Vec<Leaderboard> {
    let g_id: String = guild_id.to_string();

    match discord_user {
        Some(user) => {
            let d_id: String = user.id.to_string();
            let mut user_top_vec: Vec<Leaderboard> = Vec::new();

            let user_top = client
                .query(
                    "WITH ranked AS (
                        SELECT
                            discordid,
                            level,
                            experience,
                            ROW_NUMBER() OVER (
                                ORDER BY level DESC, experience DESC
                            ) AS position
                        FROM leveling
                        WHERE guildid = $1
                    ),
                    target AS (
                        SELECT position
                        FROM ranked
                        WHERE discordid = $2
                    )
                    SELECT
                        ranked.discordid,
                        ranked.level,
                        ranked.experience,
                        ranked.position
                    FROM ranked, target
                    WHERE ranked.position BETWEEN target.position - 5 AND target.position + 4
                    ORDER BY ranked.position ASC",
                    &[&g_id, &d_id],
                )
                .await
                .expect("Failed to get user top 10.");

            for row in user_top {
                let discordid: String = row.get("discordid");
                let level: i32 = row.get("level");
                let position: i64 = row.get("position");

                user_top_vec.push(Leaderboard {
                    discordid,
                    level,
                    position,
                });
            }

            return user_top_vec;
        }
        None => {
            let mut top: Vec<Leaderboard> = Vec::new();

            let top_ten = client
                .query(
                    "SELECT
                        discordid,
                        level,
                        ROW_NUMBER() OVER (
                            ORDER BY level DESC, experience DESC
                        ) AS position
                    FROM leveling
                    WHERE guildid = $1
                    ORDER BY level DESC, experience DESC
                    LIMIT 10",
                    &[&g_id],
                )
                .await
                .expect("Failed to get the top 10 of the leaderboard.");

            for row in top_ten {
                let discordid: String = row.get("discordid");
                let level: i32 = row.get("level");
                let position: i64 = row.get("position");

                top.push(Leaderboard {
                    discordid,
                    level,
                    position,
                });
            }

            return top;
        }
    }
}
