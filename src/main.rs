use ::serenity::all::prelude::GatewayIntents;
use chrono::Local;
use poise::serenity_prelude as serenity;
use std::env;
use std::sync::Arc;
use tokio_postgres::{Client, NoTls};

mod commands;
mod database;
mod events;
mod structs;

pub struct Data {
    pub ps_client: Arc<Client>,
}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Framework<'a> = poise::FrameworkContext<'a, Data, Error>;

pub fn time_log() -> String {
    let timestamp = Local::now().format("%H:%M:%S");
    let mut buffer = String::new();
    let _ = timestamp.write_to(&mut buffer);

    return buffer;
}

async fn event_handler(framework: Framework<'_>, event: &serenity::FullEvent) -> Result<(), Error> {
    let ctx = framework.serenity_context;
    let client = &framework.user_data.ps_client;

    // Give us a console info whenever the bot is ready.
    events::ready::bot::ready(&time_log(), event, framework)?;

    // Message events
    events::message::nexus::tags(event, ctx).await?;
    events::message::link::forward(event, ctx).await?;
    events::message::leveling::main(&time_log(), event, ctx, client).await?;

    // GuildJoin
    events::join::user::main(event, ctx, client).await?;
    events::join::bot::main(event, ctx, client).await?;

    // Dev Events
    events::message::dev::main(event, ctx, client).await?;

    // Log Events
    events::logs::member_join::main(event, ctx, client).await?;
    events::logs::member_leave::main(event, ctx, client).await?;
    events::logs::message_remove::main(event, ctx, client).await?;
    events::logs::channel_update::main(event, ctx, client).await?;
    events::logs::ban_add::main(event, ctx, client).await?;
    events::logs::ban_remove::main(event, ctx, client).await?;

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 || args[1] != "---env" {
        eprintln!("Usage: <bot> --env <path-to-env-file>");
        std::process::exit(1);
    }

    dotenv::from_path(&args[2]).expect("Failed to load environment file");

    let token: String = env::var("DISCORD_TOKEN").expect("Missing DISCORD_TOKEN");
    let host: String = env::var("PS_HOST").expect("Missing PS_HOST");
    let user: String = env::var("PS_USER").expect("Missing PS_USER");
    let password: String = env::var("PS_PASSWORD").expect("Missing PS_PASSWORD");
    let dbname: String = env::var("PS_DBNAME").expect("Missing PS_DBNAME");

    let (ps_client, connection) = tokio_postgres::connect(
        &format!(
            "host={} user={} password={} dbname={}",
            host, user, password, dbname
        ),
        NoTls,
    )
    .await?;

    println!("[{}] Connection to postgres succesfull.", time_log());

    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("[{}] Postgres connection error: {}", time_log(), e);
        }
    });

    let ps_client = Arc::new(ps_client);

    database::main::create_table(ps_client.as_ref()).await;

    let intents = GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;

    let mut cache_settings = serenity::cache::Settings::default();
    cache_settings.max_messages = 250;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                commands::database::reset_level(),
                commands::leveled::leveled(),
                commands::leaderboard::leaderboard(),
                commands::server::server(),
            ],
            event_handler: move |framework, event| Box::pin(event_handler(framework, event)),
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            let ps_client = ps_client.clone();

            Box::pin(async move {
                poise::builtins::register_globally(
                    ctx,
                    &framework.options().commands,
                    // serenity::GuildId::new(1278051511087399114),
                )
                .await?;
                Ok(Data { ps_client })
            })
        })
        .build();

    let client = serenity::ClientBuilder::new(token, intents)
        .cache_settings(cache_settings)
        .framework(framework)
        .await;
    client.unwrap().start().await.unwrap();

    Ok(())
}
