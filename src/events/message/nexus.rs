use crate::{Error, structs::nexus::Response, structs::nexus::Tag};
use dotenv::dotenv;
use poise::serenity_prelude as serenity;
use regex::Regex;
use std::env;

pub async fn tags(event: &serenity::FullEvent, _ctx: &serenity::Context) -> Result<(), Error> {
    if let serenity::FullEvent::Message { new_message } = event {
        if new_message.author.bot == true {
            return Ok(());
        }

        let re = Regex::new(r"https?://www\.nexusmods\.com/[^/\s]+/mods/\d+/?")?;

        let results: Vec<&str> = re
            .find_iter(&new_message.content)
            .map(|m| m.as_str())
            .collect();

        if results.len() == 1 {
            let typo =
                Regex::new(r"^https?://(?:www\.)?nexusmods\.com/([^/]+)/mods/(\d+)/?(?:\?.*)?$")
                    .unwrap();

            if let Some(caps) = typo.captures(results[0]) {
                dotenv().ok();
                let request_url = format!(
                    "https://api.nexusmods.com/v3/games/{game_domain}/mods/{game_scoped_id}",
                    game_domain = &caps[1],
                    game_scoped_id = &caps[2]
                );

                let token = env::var("NEXUS_KEY").expect("missing NEXUS_KEY");
                let client = reqwest::Client::new();
                let response = client
                    .get(request_url)
                    .header("apikey", token)
                    .send()
                    .await?;

                let game_mod: Response = response.json().await?;

                let tags: Vec<Tag> = game_mod.data.tags;

                for tag in tags {
                    if tag.id == "4488" {
                        new_message
                            .react(_ctx, serenity::ReactionType::Unicode("🤖".to_string()))
                            .await?;
                    }
                }
            }
        }
    }

    Ok(())
}
