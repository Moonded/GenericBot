use crate::{Context, Error, database::settings};
use poise::serenity_prelude as serenity;
use serenity::model::id::GuildId;

#[poise::command(
    slash_command,
    subcommands("join_fix", "log_channel"),
    subcommand_required,
    default_member_permissions = "ADMINISTRATOR"
)]
pub async fn server(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(slash_command)]
pub async fn join_fix(ctx: Context<'_>) -> Result<(), Error> {
    let client = &ctx.data().ps_client;
    let guild_id: GuildId = ctx.guild_id().expect("Command ran outside of a Guild.");

    let guild = guild_id.to_partial_guild(ctx.serenity_context()).await?;

    settings::server_setup(client, &guild_id).await;

    let response = format!(
        "{} has been fixed. Default settings have been loaded.",
        guild.name
    );
    ctx.reply(response).await?;

    Ok(())
}

#[poise::command(slash_command)]
pub async fn log_channel(
    ctx: Context<'_>,
    #[description = "Set logging channel. Required ID."] id: String,
) -> Result<(), Error> {
    let client = &ctx.data().ps_client;
    let guild_id: GuildId = ctx.guild_id().expect("Command ran outside of a Guild.");

    settings::set_log_channel(client, &guild_id, id.clone()).await;

    let response = format!("<#{}> has been set as the log channel.", id);
    ctx.reply(response).await?;

    Ok(())
}
