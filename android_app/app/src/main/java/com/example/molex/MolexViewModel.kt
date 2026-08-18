package com.example.molex

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.Base64
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import uniffi.molex_core.* // Importamos nuestro puente de Rust

// Representa una conexión guardada
data class SshSession(val name: String, val host: String, val user: String, val pass: String)

class MolexViewModel : ViewModel() {
    // Lista de sesiones guardadas
    var savedSessions = mutableStateListOf<SshSession>()

    // Variables de estado (¡Con la IP estática de tu Arch Linux!)
    var host by mutableStateOf("192.168.100.46")
    var username by mutableStateOf("daniel")
    var password by mutableStateOf("")
    var terminalOutput by mutableStateOf("Esperando acción...")
    var isLoading by mutableStateOf(false)

    // Contenedor para la imagen de la pantalla
    var screenBitmap by mutableStateOf<Bitmap?>(null)

    // Función para cargar una sesión al estado activo
    fun connectToSession(session: SshSession) {
        this.host = session.host
        this.username = session.user
        this.password = session.pass
    }

    // Función para guardar una nueva conexión
    fun saveAndConnect(name: String) {
        val newSession = SshSession(name, host, username, password)
        if (!savedSessions.contains(newSession)) {
            savedSessions.add(newSession)
        }
    }

    fun fetchMetrics() {
        isLoading = true
        terminalOutput = "Obteniendo métricas de hardware..."
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val client = MolexClient(ServerProfile(host, 22u, username, password, null))
                val metrics = withTimeout(5000L) { client.getSystemMetrics() }

                withContext(Dispatchers.Main) {
                    terminalOutput = "🖥️ OS: ${metrics.osInfo}\n🧠 RAM: ${metrics.ramUsage}\n⚙️ CPU: ${metrics.cpuLoad}"
                    isLoading = false
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) {
                    terminalOutput = "❌ Error: ${e.message}"
                    isLoading = false
                }
            }
        }
    }

    fun fetchScreen() {
        isLoading = true
        terminalOutput = "Capturando framebuffer de Wayland..."
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val client = MolexClient(ServerProfile(host, 22u, username, password, null))

                // IMPORTANTE: UniFFI lo nombra TargetOs (con 's' minúscula)
                val base64Image = withTimeout(8000L) { client.getScreenFrame(TargetOs.LINUX_WAYLAND) }

                // Decodificamos la imagen
                val imageBytes = Base64.decode(base64Image, Base64.NO_WRAP)
                val decodedBitmap = BitmapFactory.decodeByteArray(imageBytes, 0, imageBytes.size)

                withContext(Dispatchers.Main) {
                    screenBitmap = decodedBitmap
                    terminalOutput = "✅ Pantalla recibida (${imageBytes.size / 1024} KB)"
                    isLoading = false
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) {
                    terminalOutput = "❌ Error: ${e.message}"
                    isLoading = false
                }
            }
        }
    }
}