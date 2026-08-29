use std::sync::{Arc, OnceLock};
use russh::client::Handle;
use crate::models::{ServerProfile, MolexError};
use crate::screen::TargetOS;
use crate::SystemMetrics;
use tokio::sync::Mutex;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
use std::time::Duration;

static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_rt() -> &'static tokio::runtime::Runtime {
    RT.get_or_init(|| tokio::runtime::Runtime::new().expect("Error al iniciar Tokio"))
}

pub struct MolexHandler;

#[async_trait::async_trait]
impl russh::client::Handler for MolexHandler {
    type Error = russh::Error;
    async fn check_server_key(&mut self, _server_public_key: &russh_keys::key::PublicKey) -> Result<bool, Self::Error> {
        Ok(true) 
    }
}

#[derive(uniffi::Object)]
pub struct MolexClient {
    pub profile: ServerProfile,
    // 🛡️ FIX: Metemos el Handle dentro de una caja fuerte compartida (Arc + Mutex)
    session: Mutex<Option<Arc<Mutex<Handle<MolexHandler>>>>>,
    last_frame_hash: Mutex<u64>,
}

impl MolexClient {
    async fn get_session(&self) -> Result<Arc<Mutex<Handle<MolexHandler>>>, MolexError> {
        let mut session_guard = self.session.lock().await;
        
        // Si ya tenemos la conexión abierta, devolvemos un clon de la LLAVE de la caja (Arc), no el socket.
        if let Some(shared_handle) = session_guard.as_ref() {
            return Ok(shared_handle.clone());
        }

        let pass = self.profile.password.clone().unwrap_or_default();
        if pass.is_empty() {
            return Err(MolexError::Generic("Contraseña vacía. Escríbela en la app primero.".to_string()));
        }

        let config = Arc::new(russh::client::Config::default());
        let sh = MolexHandler;
        
        let addr = format!("{}:{}", self.profile.host, self.profile.port);
        let connect_future = russh::client::connect(config, addr, sh);
        
        let mut handle = match tokio::time::timeout(Duration::from_secs(3), connect_future).await {
            Ok(Ok(h)) => h,
            Ok(Err(e)) => return Err(MolexError::Generic(format!("Fallo SSH: {}", e))),
            Err(_) => return Err(MolexError::Generic("Timeout: La IP no responde.".to_string())),
        };
        
        let auth_future = handle.authenticate_password(&self.profile.username, pass);
        let auth_res = match tokio::time::timeout(Duration::from_secs(3), auth_future).await {
            Ok(Ok(res)) => res,
            Ok(Err(e)) => return Err(MolexError::Generic(format!("Fallo Auth: {}", e))),
            Err(_) => return Err(MolexError::Generic("Timeout de autenticación.".to_string())),
        };
        
        if !auth_res {
            return Err(MolexError::Generic("Contraseña incorrecta.".to_string()));
        }

        // Metemos el Handle en la caja fuerte y guardamos el Arc
        let shared_handle = Arc::new(Mutex::new(handle));
        *session_guard = Some(shared_handle.clone());
        
        Ok(shared_handle)
    }
}

#[uniffi::export]
impl MolexClient {
    #[uniffi::constructor]
    pub fn new(profile: ServerProfile) -> Arc<Self> {
        Arc::new(Self { 
            profile,
            session: Mutex::new(None),
            last_frame_hash: Mutex::new(0),
        })
    }

    pub fn get_system_metrics(&self) -> Result<SystemMetrics, MolexError> {
        get_rt().block_on(async {
            let session_arc = self.get_session().await?;
            let mut session = session_arc.lock().await; // Abrimos la caja fuerte para este bloque
            
            let os_info = crate::shell::run_command(&mut *session, "uname -sr").await.unwrap_or_else(|_| "Desconocido".to_string()).replace("\n", "");
            let ram_usage = crate::shell::run_command(&mut *session, "free -m | awk '/Mem:/ {print $3\"MB / \"$2\"MB\"}'").await.unwrap_or_else(|_| "0MB / 0MB".to_string()).replace("\n", "");
            let cpu_load = crate::shell::run_command(&mut *session, "top -bn1 | grep 'Cpu(s)' | awk '{print $2 + $4\"%\"}'").await.unwrap_or_else(|_| "0%".to_string()).replace("\n", "");
            
            Ok(SystemMetrics { os_info, ram_usage, cpu_load })
        })
    }

    pub fn get_screen_frame(&self, os: TargetOS) -> Result<String, MolexError> {
        get_rt().block_on(async {
            let session_arc = self.get_session().await?;
            let mut session = session_arc.lock().await;
            
            let base64_image = crate::screen::capture_display(&mut *session, os).await?;
            
            let mut hasher = DefaultHasher::new();
            base64_image.hash(&mut hasher);
            let current_hash = hasher.finish();

            let mut last_hash = self.last_frame_hash.lock().await;
            if *last_hash == current_hash {
                return Ok("SAME_FRAME".to_string());
            }
            
            *last_hash = current_hash;
            Ok(base64_image)
        })
    }

    pub fn send_mouse_click(&self, x_percent: f32, y_percent: f32, is_right_click: bool) -> Result<(), MolexError> {
        get_rt().block_on(async {
            let session_arc = self.get_session().await?;
            let mut session = session_arc.lock().await;
            
            let x = (x_percent * 1920.0) as i32;
            let y = (y_percent * 1080.0) as i32;
            let click_btn = if is_right_click { "3" } else { "1" };
            let cmd = format!("export YDOTOOL_SOCKET=/tmp/.ydotool_socket && ydotool mousemove -a {} {} && sleep 0.05 && ydotool click {}", x, y, click_btn);
            
            crate::shell::run_command(&mut *session, &cmd).await.map_err(MolexError::Generic)?;
            Ok(())
        })
    }
}
