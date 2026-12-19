use crate::{Context, Error, database::db_leaderboard::get_top_ten};
use poise::serenity_prelude as serenity;

#[poise::command(slash_command)]
pub async fn leaderboard(
    ctx: Context<'_>,
    #[description = "Select a user."] user: Option<serenity::User>,
) -> Result<(), Error> {
    let client = &ctx.data().ps_client;
    let guild_id = ctx.guild_id().expect("Exoected a Guild. Didn't find one.");

    let top_ten = get_top_ten(client, user.clone(), guild_id).await;

    let mut users = String::new();
    let mut levels = String::new();

    for entry in &top_ten {
        users.push_str(&format!("**#{}** <@{}>\n", entry.position, entry.discordid));

        levels.push_str(&format!("{}\n", entry.level));
    }

    let embed = serenity::builder::CreateEmbed::new()
        .title("Leaderboard")
        .field("Users", users, true)
        .field("Level", levels, true);

    let mut reply = poise::CreateReply::default().embed(embed).allowed_mentions(
        serenity::CreateAllowedMentions::new()
            .all_users(false)
            .all_roles(false)
            .everyone(false)
            .replied_user(false),
    );

    if user.is_some() {
        reply = reply.ephemeral(true)
    }

    ctx.send(reply).await?;

    Ok(())
}
