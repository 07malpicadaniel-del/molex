use russh::client::Handle;
use russh::ChannelMsg;
use crate::ssh_client::MolexHandler;

/// Función asíncrona que toma una sesión activa, ejecuta un comando y devuelve el output
pub async fn run_command(
    session: &mut Handle<MolexHandler>,
    command: &str,
) -> Result<String, String> {
    
    // 1. Solicitamos al servidor abrir un nuevo canal de comunicación
    let mut channel = session.channel_open_session().await
        .map_err(|e| format!("Error al abrir canal SSH: {}", e))?;

    // 2. Ejecutamos el comando enviado por el usuario
    channel.exec(true, command).await
        .map_err(|e| format!("Error al ejecutar comando: {}", e))?;

    // 3. Leemos el flujo de datos (stdout/stderr) asíncronamente
    let mut output = String::new();
    
    while let Some(msg) = channel.wait().await {
        match msg {
            ChannelMsg::Data { ref data } => {
                // Stdout estándar
                output.push_str(&String::from_utf8_lossy(data));
            }
            ChannelMsg::ExtendedData { ref data, .. } => {
                // Stderr (Errores)
                output.push_str(&String::from_utf8_lossy(data));
            }
            ChannelMsg::Eof | ChannelMsg::Close => {
                // El servidor terminó de enviar datos
                break;
            }
            _ => {}
        }
    }

    Ok(output)
}
