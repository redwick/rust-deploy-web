use std::error::Error as StdError;
use tokio::{signal, spawn};
use tokio_schedule::{every, Job};

mod config;
mod chats;
mod telegram;
mod update;

#[tokio::main]
async fn main() -> Result<(), Box<dyn StdError>> {

    let telegram = spawn(telegram::start_bot());
    let update = spawn(every(1).minute()
        .perform(|| async {
           update::start_check().await
        }));
    tokio::select! {
        _ = signal::ctrl_c() => {
            telegram.abort();
            update.abort();
        },
    }
    Ok(())
}


