use crate::{Error, database::db_leveling};
use ::serenity::model::id::{GuildId, RoleId, UserId};
use poise::serenity_prelude as serenity;
use serenity::model::channel::Message;
use std::env;
use tokio_postgres::Client;

pub async fn main(
    timestamp: &String,
    event: &serenity::FullEvent,
    _ctx: &serenity::Context,
    client: &Client,
) -> Result<(), Error> {
    if let serenity::FullEvent::Message { new_message } = event {
        if new_message.author.bot == true {
            return Ok(());
        }

        let discord_id = new_message.author.id;
        let guild_id = new_message.guild_id.unwrap();

        let [level, experience] = db_leveling::get_user_level(client, discord_id, guild_id).await;

        let calc_xp = xp_calculate(new_message, level);

        let [new_level, new_experience] = level_calculate(experience, calc_xp, level);
        println!(
            "[{}] User {} is level {} with {} experience.",
            timestamp, new_message.author.name, level, experience
        );

        if new_level > level {
            println!(
                "[{}] {} just leveled up. {} -> {}!",
                timestamp, new_message.author.name, level, new_level
            );

            let reply = serenity::CreateMessage::default()
                .allowed_mentions(
                    serenity::CreateAllowedMentions::new()
                        .all_users(false)
                        .all_roles(false)
                        .everyone(false)
                        .replied_user(false),
                )
                .content(format!(
                    "{} just leveled up. {} -> {}!",
                    new_message.author, level, new_level
                ));

            new_message.channel_id.send_message(_ctx, reply).await?;
        }

        db_leveling::update_user(client, new_level, new_experience, discord_id, guild_id).await;

        let member = guild_id.member(_ctx, discord_id).await?;

        let member_roles = &member.roles;

        let roles = db_leveling::remove_role(client, guild_id, member_roles.clone()).await;

        if let Some(ids) = roles {
            for id in ids {
                member.remove_role(_ctx, id).await?;

                println!(
                    "[{}] Removed leveld role from {}",
                    timestamp, member.user.name
                );
            }
        }

        let role_id = leveled_roles(client, discord_id, guild_id).await;

        if let Some(id) = role_id {
            let has_roles = member_roles.iter().any(|role| *role == id);

            if has_roles {
                return Ok(());
            }

            member.add_role(_ctx, id).await?;
            println!("[{}] Added leveld role to {}", timestamp, member.user.name);
        }
    }

    Ok(())
}

fn xp_calculate(message: &Message, level: i32) -> i32 {
    // let words_collection: Vec<&str> = message.content.trim().split_ascii_whitespace().collect();
    // let word_count: f32 = words_collection.len() as f32;
    // let attachment_size: f32 = message.attachments.len() as f32;
    // let raw_xp = (word_count * 0.5 + attachment_size * 25.0) / (1.0 + level as f32 * 0.1);

    // return raw_xp.round() as i32;

    let word_count = message.content.split_ascii_whitespace().count() as i32;
    let attachment_count = message.attachments.len() as i32;
    let level_multiplier = 100 + level.max(0) * 5;
    let base_xp = word_count.min(200) * 2;
    let attachment_xp = attachment_count.min(5) * 5;
    let total_xp = base_xp + attachment_xp;

    return (total_xp * 100 / level_multiplier).max(1);
}

fn level_calculate(current_xp: i32, calc_xp: i32, old_level: i32) -> [i32; 2] {
    let xp_coefficient: i32 = env::var("XP_COEFFICIENT")
        .expect("missing XP_COEFFICIENT")
        .parse::<i32>()
        .unwrap();

    let mut xp = current_xp.max(0) + calc_xp.max(0);
    let mut level = old_level.max(0);

    while xp >= (level + 1) * xp_coefficient {
        xp -= (level + 1) * xp_coefficient;
        level += 1;
    }

    return [level, xp];
}

async fn leveled_roles(client: &Client, user_id: UserId, guild_id: GuildId) -> Option<RoleId> {
    let role = db_leveling::role_give(client, guild_id, user_id).await;

    match role {
        Some(role_string) => {
            let role_id = role_string
                .parse::<u64>()
                .expect("Error parsing role string.");
            return Some(serenity::RoleId::new(role_id));
        }
        None => {
            return None;
        }
    }
}
