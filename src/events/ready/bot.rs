use crate::{Error, Framework};
use poise::serenity_prelude as serenity;

pub fn ready(
    timestamp: &String,
    event: &serenity::FullEvent,
    _framework: Framework,
) -> Result<(), Error> {
    if let serenity::FullEvent::Ready { data_about_bot } = event {
        println!(
            "[{}] Logged into {}. Running on {} server(s).",
            timestamp,
            data_about_bot.user.name,
            data_about_bot.guilds.len()
        );
    }

    Ok(())
}
