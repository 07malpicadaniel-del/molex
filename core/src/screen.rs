use russh::client::Handle;
use crate::ssh_client::MolexHandler;
use crate::shell::run_command;

/// Define el sistema operativo objetivo para usar el comando de captura correcto
#[derive(uniffi::Enum)]
pub enum TargetOS {
    LinuxWayland,
    LinuxX11,
    MacOS,
    Windows,
}

/// Ejecuta el comando de captura remoto y devuelve la imagen en Base64
pub async fn capture_display(session: &mut Handle<MolexHandler>, os: TargetOS) -> Result<String, String> {
    let cmd = match os {
        // En Gentoo/Wayland (como tu entorno Niri), grim es el estándar. Comprimimos y pasamos a base64
        TargetOS::LinuxWayland => "grim -t jpeg -q 50 - | base64 -w 0",
        // En Linux tradicional con X11
        TargetOS::LinuxX11 => "scrot -z -q 50 -e 'cat $f | base64 -w 0; rm $f'",
        // En Mac
        TargetOS::MacOS => "screencapture -t jpg -x -c && pbpaste | base64",
        // En Windows (usando PowerShell para capturar la pantalla principal)
        TargetOS::Windows => "powershell.exe -Command \"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{PRTSC}'); Start-Sleep -Milliseconds 250; $img = [System.Windows.Forms.Clipboard]::GetImage(); $str = New-Object System.IO.MemoryStream; $img.Save($str, [System.Drawing.Imaging.ImageFormat]::Jpeg); [Convert]::ToBase64String($str.ToArray())\"",
    };

    run_command(session, cmd).await
}
