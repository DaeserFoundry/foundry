// env values
const APP_ID: Option<&str> = option_env!("APP_ID");
const RESOURCES_FILE: Option<&str> = option_env!("RESOURCES_FILE");

// fetchers
pub fn app_id() -> &'static str {
    APP_ID.expect("APP_ID not set at compile time")
}

pub fn resources_file() -> &'static str {
    RESOURCES_FILE.expect("RESOURCES_FILE not set at compile time")
}
