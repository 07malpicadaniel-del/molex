// src/models.rs

/// Perfil de conexión que recibiremos desde la UI de Kotlin
#[derive(uniffi::Record)]
pub struct ServerProfile {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

