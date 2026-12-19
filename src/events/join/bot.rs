use crate::{Error, time_log};
use poise::serenity_prelude as serenity;

use crate::database::settings::server_setup;

pub async fn main(
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::GuildIntegrationsUpdate { guild_id } = event {
        server_setup(client, &guild_id).await;

        println!("[{}] Default server setup run.", time_log());
    }

    Ok(())
}
