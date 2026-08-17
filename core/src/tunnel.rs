use russh::client::Handle;
use tokio::net::TcpListener;
use tokio::io::copy_bidirectional;
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::ssh_client::MolexHandler;

/// Inicia el túnel de reenvío de puertos (Local Port Forwarding)
pub async fn start_local_forwarding(
    session: Arc<Mutex<Handle<MolexHandler>>>,
    local_port: u16,
    remote_host: String,
    remote_port: u32,
) -> Result<(), String> {
    
    // 1. Levantamos un listener local usando Tokio
    let bind_addr = format!("127.0.0.1:{}", local_port);
    let listener = TcpListener::bind(&bind_addr).await
        .map_err(|e| format!("Error al enlazar el puerto local {}: {}", local_port, e))?;

    // 2. Loop infinito para aceptar conexiones entrantes
    loop {
        let (mut local_socket, _) = match listener.accept().await {
            Ok(res) => res,
            Err(_) => continue,
        };

        // Clonamos el "puntero inteligente" Arc
        let session_arc = Arc::clone(&session);
        let r_host = remote_host.clone();
        
        // 3. Lanzamos un hilo asíncrono por cada conexión entrante
        tokio::spawn(async move {
            
            let handle = session_arc.lock().await;
            let channel_result = handle.channel_open_direct_tcpip(r_host, remote_port, "127.0.0.1", local_port as u32).await;
            drop(handle);

            // C) SOLUCIÓN: Si el canal se abre, lo convertimos en un Stream compatible con Tokio
            if let Ok(remote_channel) = channel_result {
                let mut remote_stream = remote_channel.into_stream(); // <- Adaptador mágico
                let _ = copy_bidirectional(&mut local_socket, &mut remote_stream).await;
            }
        });
    }
}
