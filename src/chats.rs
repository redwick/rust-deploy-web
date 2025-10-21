use std::fs::File;
use tokio::fs::remove_file;
use crate::config::config_text;
use std::error::Error as StdError;
use std::io::{Read, Write};

pub async fn save_chat(chat_id: String) -> Result<(), Box<dyn StdError>> {
    let app_path = config_text("app_path");
    let text = get_chats().unwrap_or_default();
    let saved_chats: Vec<&str> = text.split(",").collect();
    remove_file( format!("{app_path}chats")).await.unwrap_or_default();
    let mut file = File::create(format!("{app_path}chats"))?;
    let mut new_chats: Vec<&str> = vec![];
    saved_chats.iter().filter(|s| !s.is_empty()).for_each(|s| new_chats.push(s));
    new_chats.push(chat_id.as_str());
    file.write_all(new_chats.join(",").as_bytes())?;
    Ok(())
}
pub async fn remove_chat(chat_id: String) -> Result<(), Box<dyn StdError>> {
    let app_path = config_text("app_path");
    let text = get_chats().unwrap_or_default();
    let saved_chats = text.split(",");
    let new_chats: Vec<&str> = saved_chats.filter(|s| s != &chat_id).collect();
    remove_file( format!("{app_path}chats")).await.unwrap_or_default();
    let mut file = File::create(format!("{app_path}chats"))?;
    file.write_all(new_chats.join(",").as_bytes())?;
    Ok(())
}
pub async fn is_in_chat(chat_id: String) -> bool {
    let text = get_chats().unwrap_or_default();
    let saved_chats: Vec<&str> = text.split(",").collect();
    saved_chats.contains(&chat_id.as_str())
}
pub fn get_chats() -> Result<String, Box<dyn StdError>> {
    let app_path = config_text("app_path");
    let mut file = File::open(format!("{app_path}chats"))?;
    let mut res = String::new();
    file.read_to_string(&mut res)?;
    Ok(res)
}