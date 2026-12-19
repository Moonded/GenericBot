use crate::{Error, database::settings::guild_settings};
use poise::serenity_prelude as serenity;
use serenity::model::id::ChannelId;

pub async fn main(
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::MessageDelete {
        channel_id,
        deleted_message_id,
        guild_id,
    } = event
    {
        let Some(guild_id) = guild_id else {
            return Ok(());
        };

        let guild_settings = guild_settings(client, guild_id).await;

        let settings_option: Option<String> = guild_settings.try_get("modLog")?;

        match settings_option {
            Some(settings_channel_id) => {
                let id = settings_channel_id
                    .parse::<u64>()
                    .expect("Expected u64 Channel id.");

                let log_channel = ChannelId::new(id);

                let embed_footer = serenity::builder::CreateEmbedFooter::new(format!(
                    "ID: {}",
                    deleted_message_id
                ));

                let old_message = _ctx.cache.message(channel_id, deleted_message_id);

                let description = old_message
                    .map(|message| message.content.clone())
                    .unwrap_or_else(|| "Message content unavailable.".to_string());

                let embed = serenity::builder::CreateEmbed::new()
                    .title("Message Removed")
                    .color(serenity::Color::from_rgb(255, 0, 0))
                    .description(format!("`{}`", description))
                    .footer(embed_footer);

                let builder = serenity::CreateMessage::default()
                    .allowed_mentions(
                        serenity::CreateAllowedMentions::new()
                            .all_users(false)
                            .all_roles(false)
                            .everyone(false)
                            .replied_user(false),
                    )
                    .embed(embed);

                log_channel.send_message(_ctx, builder).await?;
            }
            None => return Ok(()),
        }
    }
    Ok(())
}
