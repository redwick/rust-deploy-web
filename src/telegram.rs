use teloxide::prelude::Message;
use teloxide::prelude::*;
use teloxide::Bot;
use teloxide::types::BotCommand;
use crate::chats::{get_chats, is_in_chat, remove_chat, save_chat};
use crate::update::build_web_now;

pub async fn start_bot() {
    let bot = Bot::from_env();
    bot.set_my_commands(bot_commands()).await.unwrap_or_default();
    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        let r = msg.text().unwrap_or_default();
        if r == "/subscribe"{
            save_chat(msg.chat.id.to_string()).await.unwrap_or_default();
            bot.send_message(msg.chat.id, format!("You have been subscribed")).await?;
        }
        if r == "/unsubscribe"{
            remove_chat(msg.chat.id.to_string()).await.unwrap_or_default();
            bot.send_message(msg.chat.id, format!("You have been unsubscribed")).await?;
        }
        if r == "/status"{
            let status = if is_in_chat(msg.chat.id.to_string()).await { "subscribed" } else { "unsubscribed" };
            bot.send_message(msg.chat.id, format!("You are {status}")).await?;
        }
        if r == "/deploy_web"{
            tokio::spawn(async { build_web_now().await});
        }
        if r == "/chat_id"{
            bot.send_message(msg.chat.id, msg.chat.id.to_string()).await?;
        }
        Ok(())
    }).await;
}
pub async fn send_message(message: String) -> Result<(), Box<dyn std::error::Error>> {
    let bot = Bot::from_env();
    let text = get_chats().unwrap_or_default();
    let chat_ids: Vec<&str> = text.split(",").collect();
    let chat_ids_filter = chat_ids.iter().filter(|s| !s.is_empty());
    for chat_id in chat_ids_filter {
        bot.send_message(chat_id.to_string(), &message).await.unwrap();
    }
    Ok(())
}
pub fn bot_commands() -> Vec<BotCommand> {
    vec![
        BotCommand::new("subscribe", "subscribe to notifications"),
        BotCommand::new("unsubscribe", "unsubscribe to notifications"),
        BotCommand::new("status", "status of notifications"),
        BotCommand::new("deploy_web", "deploy web app now"),
        BotCommand::new("chat_id", "show chat id"),
    ]
}