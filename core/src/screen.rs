use russh::client::Handle;
use crate::models::MolexError;

#[derive(uniffi::Enum)]
pub enum TargetOS {
    LinuxWayland,
    LinuxX11,
    Windows,
    Macos,
}

pub async fn capture_display(session: &mut Handle<crate::ssh_client::MolexHandler>, os: TargetOS) -> Result<String, MolexError> {
    let cmd = match os {
        TargetOS::LinuxWayland => {
            // El truco maestro: Buscar dinámicamente el socket de Wayland y exportarlo antes de tomar la captura
            "export XDG_RUNTIME_DIR=/run/user/$(id -u) && export WAYLAND_DISPLAY=$(ls $XDG_RUNTIME_DIR | grep -E '^wayland-[0-9]+$' | head -n 1) && grim -t jpeg -q 40 - | base64 -w 0"
        },
        TargetOS::LinuxX11 => "DISPLAY=:0 scrot -z - | base64 -w 0",
        TargetOS::Windows => "echo 'Windows en desarrollo'",
        TargetOS::Macos => "echo 'macOS en desarrollo'",
    };

    let result = crate::shell::run_command(session, cmd).await.map_err(MolexError::Generic)?;

    // Limpiamos los saltos de línea que añade bash
    let cleaned = result.replace("\n", "").replace("\r", "");

    // 🛡️ Filtro de Seguridad: Si bash nos devuelve un error en lugar de Base64
    if cleaned.contains("failed") || cleaned.contains("error") || cleaned.contains("command not found") || cleaned.is_empty() {
        return Err(MolexError::Generic(format!("Error en el servidor gráfico: {}", result)));
    }

    Ok(cleaned)
}
