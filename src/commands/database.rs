use crate::{Context, Error, database::db_leveling::level_reset};
use poise::serenity_prelude as serenity;
use serenity::model::id::{GuildId, UserId};
use tokio_postgres::Row;

#[poise::command(slash_command, ephemeral, default_member_permissions = "ADMINISTRATOR")]
pub async fn reset_level(
    ctx: Context<'_>,
    #[description = "Selected user"] user: serenity::User,
) -> Result<(), Error> {
    let client = &ctx.data().ps_client;

    let discord_id: UserId = user.id;
    let guild_id: GuildId = ctx.guild_id().expect("Command ran outside of a Guild.");

    let new_info: Row = level_reset(client, discord_id, guild_id).await;

    let new_level: i32 = new_info.get("level");

    let response = format!(
        "{}'s account level has been reset. New Level: {}",
        user.name, new_level
    );
    ctx.reply(response).await?;

    Ok(())
}
