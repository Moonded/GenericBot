use crate::{Error, database::settings::guild_settings};
use poise::serenity_prelude as serenity;
use serenity::model::id::ChannelId;

pub async fn main(
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &tokio_postgres::Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::GuildBanRemoval {
        guild_id,
        unbanned_user,
    } = event
    {
        let guild_settings = guild_settings(client, guild_id).await;

        let settings_option: Option<String> = guild_settings.try_get("modLog")?;

        match settings_option {
            Some(channel_id) => {
                let id = channel_id.parse::<u64>().expect("Expected u64 Channel id.");

                let log_channel = ChannelId::new(id);

                let embed_footer =
                    serenity::builder::CreateEmbedFooter::new(format!("ID: {}", unbanned_user.id));

                let embed = serenity::builder::CreateEmbed::new()
                    .title(unbanned_user.name.clone())
                    .color(serenity::Color::from_rgb(0, 255, 0))
                    .image(unbanned_user.default_avatar_url())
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
