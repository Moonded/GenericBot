use crate::Error;
use poise::serenity_prelude as serenity;
use regex::Regex;
use serenity::builder::CreateMessage;
use serenity::model::channel::{MessageReference, MessageReferenceKind};
use serenity::model::id::{ChannelId, MessageId};

pub async fn forward(event: &serenity::FullEvent, _ctx: &serenity::Context) -> Result<(), Error> {
    if let serenity::FullEvent::Message { new_message } = event {
        if new_message.author.bot == true {
            return Ok(());
        }

        let re = Regex::new(r"https:\/\/discord\.com\/channels\/(\d+)\/(\d+)\/(\d+)").unwrap();

        let mut results = vec![];
        for (_, [server_id, channel_id, message_id]) in
            re.captures_iter(&new_message.content).map(|c| c.extract())
        {
            results.push((server_id, channel_id, message_id));

            let channel_id = ChannelId::new(channel_id.parse::<u64>().unwrap());

            let message_id = MessageId::new(message_id.parse::<u64>().unwrap());

            let target_channel = new_message.channel_id;

            let reference = MessageReference::new(MessageReferenceKind::Forward, channel_id)
                .message_id(message_id);

            let builder = CreateMessage::new().reference_message(reference);
            target_channel.send_message(_ctx, builder).await?;
        }
    }

    Ok(())
}
