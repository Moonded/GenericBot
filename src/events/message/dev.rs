use crate::Error;
use poise::serenity_prelude as serenity;

use crate::database::db_leveling::get_user_level;

pub async fn main(
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::Message { new_message } = event {
        if new_message.author.bot == true {
            return Ok(());
        }

        let discord_id = new_message.author.id;
        let guild_id = new_message.guild_id.unwrap();

        get_user_level(client, discord_id, guild_id).await;
    }

    Ok(())
}
