use crate::models::ServerProfile;
use russh::client::Handler;
use async_trait::async_trait;
use std::sync::Arc;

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

#[uniffi::export]
impl MolexClient {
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

    pub async fn connect_test(&self) -> Result<String, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error TCP: {}", e))?;

        // 🛡️ Usamos nuestra nueva autenticación avanzada
        crate::auth::authenticate_session(
            &mut session, 
            &self.profile.username, 
            &self.profile.password, 
            &self.profile.private_key
        ).await?;

        Ok(format!("¡Autenticación exitosa! Acceso concedido a {}", self.profile.host))
    }

    pub async fn execute_command(&self, command: String) -> Result<String, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error TCP: {}", e))?;

        // 🛡️ Autenticación
        crate::auth::authenticate_session(
            &mut session, 
            &self.profile.username, 
            &self.profile.password, 
            &self.profile.private_key
        ).await?;

        crate::shell::run_command(&mut session, &command).await
    }

    pub async fn start_tunnel(&self, _local_port: u16, _target_host: String, _target_port: u32) -> Result<String, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error TCP: {}", e))?;

        // 🛡️ Autenticación
        crate::auth::authenticate_session(
            &mut session, 
            &self.profile.username, 
            &self.profile.password, 
            &self.profile.private_key
        ).await?;

        let (mut _session_handle, _) = (session, true);
        
        Err("Túnel en construcción: API definida exitosamente".to_string())
    }
    /// Obtiene las métricas de hardware del servidor (Fase 5)
    pub async fn get_system_metrics(&self) -> Result<crate::metrics::SystemMetrics, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error TCP: {}", e))?;

        crate::auth::authenticate_session(
            &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
        ).await?;

        crate::metrics::fetch_linux_metrics(&mut session).await
    }

    /// Captura la pantalla del servidor remoto en Base64 (Fase 4)
    pub async fn get_screen_frame(&self, os: crate::screen::TargetOS) -> Result<String, String> {
        let config = Arc::new(russh::client::Config::default());
        let address = format!("{}:{}", self.profile.host, self.profile.port);

        let mut session = russh::client::connect(config, address, MolexHandler).await
            .map_err(|e| format!("Error TCP: {}", e))?;

        crate::auth::authenticate_session(
            &mut session, &self.profile.username, &self.profile.password, &self.profile.private_key
        ).await?;

        crate::screen::capture_display(&mut session, os).await
    }
}
