use russh::client::Handle;
use crate::ssh_client::MolexHandler;
use crate::shell::run_command;

#[derive(uniffi::Record)]
pub struct SystemMetrics {
    pub os_info: String,
    pub ram_usage: String,
    pub cpu_load: String,
}

/// Obtiene telemetría básica de un servidor Linux remoto
pub async fn fetch_linux_metrics(session: &mut Handle<MolexHandler>) -> Result<SystemMetrics, String> {
    // Usamos comandos POSIX estándar para leer /proc y memoria
    let os_info = run_command(session, "uname -snr").await?;
    let ram = run_command(session, "free -m | awk 'NR==2{printf \"%sMB / %sMB\", $3,$2}'").await?;
    let cpu = run_command(session, "top -bn1 | grep 'Cpu(s)' | awk '{print $2 + $4}'").await?;

    Ok(SystemMetrics {
        os_info: os_info.trim().to_string(),
        ram_usage: ram.trim().to_string(),
        cpu_load: format!("{}%", cpu.trim()),
    })
}
