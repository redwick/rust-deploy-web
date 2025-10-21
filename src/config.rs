use config::Config;

fn configs() -> Config {
    Config::builder()
        .add_source(config::Environment::default())
        .build()
        .unwrap()
}
pub fn config_text(key: &str) -> String{
    configs().get_string(key).unwrap_or_else(|e| e.to_string())
}