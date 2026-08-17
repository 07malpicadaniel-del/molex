#[derive(uniffi::Record)]
pub struct ServerProfile {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,    // Ahora es opcional
    pub private_key: Option<String>, // Nuevo campo para guardar el texto de la llave SSH
}
