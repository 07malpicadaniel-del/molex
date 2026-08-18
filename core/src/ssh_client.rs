use crate::models::{ServerProfile, MolexError};
use russh::client::Handler;
use async_trait::async_trait;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[derive(Clone)]
pub struct MolexHandler;

#[async_trait]
impl Handler for MolexHandler {
    type Error = russh::Error;
    
    async fn check_server_key(
        &mut self,
        _server_public_key: &russh::keys::key::PublicKey,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

#[derive(uniffi::Object)]
pub struct MolexClient {
    profile: ServerProfile,
}

// 🛡️ Helper clave: Crea un reactor de Tokio al vuelo para las llamadas desde Kotlin
fn create_runtime() -> Result<Runtime, MolexError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| MolexError::Generic(format!("Error iniciando Tokio: {}", e)))
}

#[uniffi::export]
impl MolexClient {
    #[uniffi::constructor]
    pub fn new(profile: ServerProfile) -> Self {
        Self { profile }
    }

    pub fn get_status(&self) -> String {
        format!(
            "Molex Engine: Listo para conectar a {}@{}:{}",
            self.profile.username, self.profile.host, self.profile.port
        )
    }

    // Nota: Le quitamos el `async` a todas las funciones públicas
    pub fn connect_test(&self) -> Result<String, MolexError> {
        create_runtime()?.block_on(async {
            let config = Arc::new(russh::client::Config::default());
            let address = format!("{}:{}", self.profile.host, self.profile.port);

            let mut session = russh::client::connect(config, address, MolexHandler).await
                .map_err(|e| MolexError::Generic(format!("Error TCP: {}", e)))?;

            crate::auth::authenticate_session(
                &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
            ).await.map_err(MolexError::Generic)?;

            Ok(format!("¡Autenticación exitosa! Acceso concedido a {}", self.profile.host))
        })
    }

    pub fn execute_command(&self, command: String) -> Result<String, MolexError> {
        create_runtime()?.block_on(async {
            let config = Arc::new(russh::client::Config::default());
            let address = format!("{}:{}", self.profile.host, self.profile.port);

            let mut session = russh::client::connect(config, address, MolexHandler).await
                .map_err(|e| MolexError::Generic(format!("Error TCP: {}", e)))?;

            crate::auth::authenticate_session(
                &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
            ).await.map_err(MolexError::Generic)?;

            crate::shell::run_command(&mut session, &command).await.map_err(MolexError::Generic)
        })
    }

    pub fn start_tunnel(&self, _local_port: u16, _target_host: String, _target_port: u32) -> Result<String, MolexError> {
        Err(MolexError::Generic("Túnel en construcción: API definida exitosamente".to_string()))
    }

    pub fn get_system_metrics(&self) -> Result<crate::metrics::SystemMetrics, MolexError> {
        create_runtime()?.block_on(async {
            let config = Arc::new(russh::client::Config::default());
            let address = format!("{}:{}", self.profile.host, self.profile.port);

            let mut session = russh::client::connect(config, address, MolexHandler).await
                .map_err(|e| MolexError::Generic(format!("Error TCP: {}", e)))?;

            crate::auth::authenticate_session(
                &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
            ).await.map_err(MolexError::Generic)?;

            crate::metrics::fetch_linux_metrics(&mut session).await.map_err(MolexError::Generic)
        })
    }

    pub fn get_screen_frame(&self, os: crate::screen::TargetOS) -> Result<String, MolexError> {
        create_runtime()?.block_on(async {
            let config = Arc::new(russh::client::Config::default());
            let address = format!("{}:{}", self.profile.host, self.profile.port);

            let mut session = russh::client::connect(config, address, MolexHandler).await
                .map_err(|e| MolexError::Generic(format!("Error TCP: {}", e)))?;

            crate::auth::authenticate_session(
                &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
            ).await.map_err(MolexError::Generic)?;

            crate::screen::capture_display(&mut session, os).await.map_err(MolexError::Generic)
        })
    }
}
