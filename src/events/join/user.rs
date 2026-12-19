use crate::Error;
use poise::serenity_prelude as serenity;

use crate::database::db_leveling::create_user;

pub async fn main(
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::GuildMemberAddition { new_member } = event {
        if new_member.user.bot == true {
            return Ok(());
        }

        let discord_id = new_member.user.id;
        let guild_id = new_member.guild_id;

        create_user(client, discord_id, guild_id).await;
    }

    Ok(())
}
