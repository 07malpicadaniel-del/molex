use thiserror::Error;

// Le indicamos a UniFFI que este Enum se traducirá como una Excepción en Kotlin
#[derive(Debug, Error, uniffi::Error)]
pub enum MolexError {
    #[error("Molex Engine Error: {0}")]
    Generic(String),
}

#[derive(uniffi::Record)]
pub struct ServerProfile {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub private_key: Option<String>,
}
