use crate::models::ServerProfile;
use russh::client::Handler;
use async_trait::async_trait;
use std::sync::Arc;

// El "Handler" que russh necesita para gestionar eventos y llaves del servidor SSH
struct MolexHandler;

#[async_trait]
impl Handler for MolexHandler {
    type Error = russh::Error;
    
    // Firma correcta para russh 0.44: '&mut self' y retornamos 'Result<bool, Self::Error>'
    async fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::key::PublicKey,
    ) -> Result<bool, Self::Error> {
        // Retornamos 'true' para aceptar cualquier llave pública del servidor (ideal para testing)
        Ok(true)
    }
}

#[derive(uniffi::Object)]
pub struct MolexClient {
    profile: ServerProfile,
}#[uniffi::export]
impl MolexClient {
    /// Inicializa un nuevo cliente SSH con el perfil proporcionado
    #[uniffi::constructor]
    pub fn new(profile: ServerProfile) -> Self {
        Self { profile }
    }

    pub fn get_status(&self) -> String {
        format!(
            "Molex Engine: Listo para lanzar túnel hacia {}@{}:{}",
            self.profile.username, self.profile.host, self.profile.port
        )
    }

    /// Nueva función ASÍNCRONA para conectar y autenticar
    pub async fn connect_test(&self) -> Result<String, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        // 1. Establecemos la conexión TCP y el handshake
        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error de red/TCP: {}", e))?;

        // 2. Intentamos autenticarnos con la contraseña
        let auth_res = session.authenticate_password(&self.profile.username, &self.profile.password).await
            .map_err(|e| format!("Error en el proceso de autenticación: {}", e))?;

        // 3. Verificamos si el servidor nos dio acceso
        if auth_res {
            Ok(format!("¡Autenticación exitosa! Acceso concedido a {}", self.profile.host))
        } else {
            Err("Acceso denegado: Credenciales incorrectas".to_string())
        }
    }
}

