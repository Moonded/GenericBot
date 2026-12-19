use crate::{Context, Error, database::db_leveling, time_log};
use poise::serenity_prelude as serenity;
use serenity::model::id::{GuildId, RoleId};

#[poise::command(
    slash_command,
    ephemeral,
    default_member_permissions = "BAN_MEMBERS",
    subcommands("role")
)]
pub async fn leveled(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(slash_command, subcommands("set", "remove"), subcommand_required)]
pub async fn role(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[poise::command(slash_command)]
pub async fn set(
    ctx: Context<'_>,
    #[description = "Select Role"] role: serenity::Role,
    #[description = "Select Level"] level: i32,
) -> Result<(), Error> {
    let client = &ctx.data().ps_client;

    let role_id: RoleId = role.id;
    let guild_id: GuildId = ctx.guild_id().expect("Command ran outside of a Guild.");

    db_leveling::leveled_role_set(client, guild_id, role_id, level).await;

    let response = poise::CreateReply::default()
        .content(format!(
            "Added `{} at level {} into the leveled Role list.",
            role.name, level
        ))
        .ephemeral(true);

    ctx.send(response).await?;

    println!(
        "[{}] Role successfully added to Role list of Guild {}.",
        time_log(),
        guild_id
    );

    Ok(())
}

#[poise::command(slash_command)]
pub async fn remove(
    ctx: Context<'_>,
    #[description = "Select Role"] role: serenity::Role,
) -> Result<(), Error> {
    let client = &ctx.data().ps_client;

    let role_id: RoleId = role.id;
    let guild_id: GuildId = ctx.guild_id().expect("Command ran outside of a Guild.");

    match db_leveling::level_role_remove(client, guild_id, role_id).await {
        Ok(1) => {
            println!(
                "[{}] Role successfully removed of Guild {}.",
                time_log(),
                guild_id
            );

            let response = poise::CreateReply::default()
                .content(format!("Removed `{}` from leveled Role list.", role.name))
                .ephemeral(true);

            ctx.send(response).await?;
        }
        Ok(0) => {
            println!("[{}] Role was not found in Guild {}.", time_log(), guild_id);
            let response = poise::CreateReply::default()
                .content(format!(
                    "Couldn't find `{}` in leveled Role list.",
                    role.name
                ))
                .ephemeral(true);

            ctx.send(response).await?;
        }
        Ok(n) => println!("[{}] Removed {} roles.", time_log(), n),

        Err(err) => {
            eprintln!(
                "Failed to remove leveled role: {} of Guild {}",
                err, guild_id
            );

            let response = poise::CreateReply::default()
                .content(format!("Error removing role."))
                .ephemeral(true);

            ctx.send(response).await?;
        }
    }

    Ok(())
}
