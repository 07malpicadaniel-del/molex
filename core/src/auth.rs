use russh::client::Handle;
use std::sync::Arc;
use crate::ssh_client::MolexHandler;

/// Autentica la sesión probando llave privada primero, y haciendo fallback a contraseña
pub async fn authenticate_session(
    session: &mut Handle<MolexHandler>,
    username: &str,
    password: &Option<String>,
    private_key: &Option<String>,
) -> Result<bool, String> {
    
    // 1. Intentamos con la llave privada si el usuario configuró una
    if let Some(key_content) = private_key {
        // Parseamos el string crudo de la llave (Soporta ed25519, RSA, ECDSA)
        match russh_keys::decode_secret_key(key_content, None) {
            Ok(key_pair) => {
                let auth_res = session.authenticate_publickey(username, Arc::new(key_pair)).await
                    .map_err(|e| format!("Error de red al enviar la llave: {}", e))?;
                
                if auth_res {
                    return Ok(true); // ¡Llave aceptada!
                }
            }
            Err(e) => {
                return Err(format!("No se pudo decodificar la llave privada: {}", e));
            }
        }
    }

    // 2. Si no hay llave, o si el servidor la rechazó, intentamos con la contraseña
    if let Some(pass) = password {
        let auth_res = session.authenticate_password(username, pass.clone()).await
            .map_err(|e| format!("Error de red al enviar la contraseña: {}", e))?;
        
        if auth_res {
            return Ok(true); // ¡Contraseña aceptada!
        }
    }

    // 3. Si llegamos aquí, nada funcionó
    Err("Acceso denegado: El servidor rechazó las credenciales o faltan datos.".to_string())
}
