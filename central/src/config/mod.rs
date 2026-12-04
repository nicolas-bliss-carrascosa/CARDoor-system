use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub struct Configurations {
    pub ip_address: String,
    pub port: String,
    pub tcp_buff_size: usize,
    pub max_clients: usize,
    pub client_read_timeout_ms: u64,
    pub client_write_timeout_ms: u64,
    pub server_result_timeout_ms: u64,
    pub path_to_db: String,
    pub path_to_schema: String,
}

pub fn read_config(path: &str) -> Result<Configurations, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    Ok(toml::from_str(&content)?)
}
