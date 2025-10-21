use crate::config::config_text;
use async_ssh2_tokio::{AuthMethod, Client, Error, ServerCheckMethod};
use chrono::{DateTime, Datelike, TimeZone, Timelike, Utc, Weekday};
use chrono_tz::Europe::Moscow;
use chrono_tz::Tz;
use crate::telegram::send_message;


fn local_time() -> DateTime<Tz>{
    Moscow.from_utc_datetime(&Utc::now().naive_utc())
}
fn is_weekend() -> bool{
    let day = local_time().weekday();
    day == Weekday::Sat || day == Weekday::Sun
}
fn is_work_hour() -> bool{
    let hour = local_time().hour();
    hour >= 8 && hour <= 17
}
fn is_important() -> bool{
    let hour = local_time().hour();
    let minute = local_time().minute();
    hour == 18 && minute == 0
}
pub async fn start_check() {
    println!("{}", local_time());
    if is_weekend() || !is_work_hour() {
        if let Err(e) = build_web(is_important()).await{
            println!("Error: {}", e);
        }
    }
}
pub async fn build_web_now() -> () {
    if let Err(e) = build_web(true).await{
        println!("Error: {}", e);
    }
}
async fn build_web(important: bool) -> Result<(), Error> {
    let app_name = config_text("app_name") + "-web";
    let location = format!("/deploy/{app_name}/");
    let deploy_path = format!("/var/www/{app_name}/");
    let auth_method = AuthMethod::with_key_file(config_text("app_path") + "id_rsa", None);
    let client = Client::connect(
        (config_text("host_web"), 22),
        "root",
        auth_method,
        ServerCheckMethod::NoCheck,
    ).await?;
    let git_status = client.execute(format!("cd {location} && git fetch && git status").as_str()).await?;
    if git_status.stdout.contains("Your branch is behind"){
        let git_pull = client.execute(format!("cd {location} && git reset --hard && git pull").as_str()).await?;
        if !git_pull.stdout.contains("Already up to date") {
            println!("new {app_name} version, building...");
            let npm_build = client.execute(format!("cd {location} && npm install && npm run build").as_str()).await?;
            if npm_build.stdout.contains("Application bundle generation complete") {
                let dist = vec![location.as_str(), "dist", app_name.as_str(), "browser"].join("/");
                let check_dist = client.execute(format!("cd {dist} && ls").as_str()).await?;
                if check_dist.stdout.contains("index.html") {
                    println!("build success, deploying...");
                    client.execute(format!("cd {deploy_path} && rm -rf * && cd {dist} && cp -r * {deploy_path}").as_str()).await?;
                    println!("deploying done");
                    send_message(String::from(format!("New version of {app_name} has been deployed"))).await.unwrap_or_default();
                }
            }
            else{
               if important{
                   let error = npm_build.stderr;
                   println!("{}", error);
                   send_message(String::from(format!("Error building {app_name}\n. {error}"))).await.unwrap_or_default();
               }
            }
        }
    }
    Ok(())
}
