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
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import uniffi.molex_core.*

data class SshSession(val name: String, val host: String, val user: String, val pass: String)

class MolexViewModel : ViewModel() {

    private val SUPABASE_URL = "https://TU_PROYECTO.supabase.co"
    private val SUPABASE_KEY = "TU_LLAVE"

    var savedSessions = mutableStateListOf<SshSession>()
    var host by mutableStateOf("192.168.100.46")
    var username by mutableStateOf("daniel")
    var password by mutableStateOf("")
    var terminalOutput by mutableStateOf("Esperando acción...")
    var isLoading by mutableStateOf(false)
    var screenBitmap by mutableStateOf<Bitmap?>(null)
    var isStreaming by mutableStateOf(false)

    // 🚀 La magia: Mantenemos el cliente persistente en memoria
    private var sshClient: MolexClient? = null

    init {
        loadSessionsFromCloud()
    }

    private fun getClient(): MolexClient {
        if (sshClient == null) {
            sshClient = MolexClient(ServerProfile(host, 22u, username, password, null))
        }
        return sshClient!!
    }

    fun connectToSession(session: SshSession) {
        this.host = session.host
        this.username = session.user
        this.password = session.pass
        this.sshClient = null // Reseteamos la sesión si cambias de computadora
    }

    fun loadSessionsFromCloud() {
        terminalOutput = "☁️ Descargando sesiones desde Supabase..."
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val db = SupabaseDb(SUPABASE_URL, SUPABASE_KEY)
                val cloudHosts = db.getHosts()

                withContext(Dispatchers.Main) {
                    savedSessions.clear()
                    cloudHosts.forEach { host ->
                        savedSessions.add(SshSession(host.name, host.ipAddress, host.username, ""))
                    }
                    terminalOutput = "✅ ¡${cloudHosts.size} sesiones descargadas!"
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) {
                    terminalOutput = "❌ Error al descargar: ${e.message}"
                }
            }
        }
    }

    fun saveAndConnect(name: String) {
        val newSession = SshSession(name, host, username, password)
        if (!savedSessions.contains(newSession)) {
            savedSessions.add(newSession)
        }

        terminalOutput = "☁️ Sincronizando con Supabase..."
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val db = SupabaseDb(SUPABASE_URL, SUPABASE_KEY)
                db.insertHost(name, host, username)

                withContext(Dispatchers.Main) {
                    terminalOutput = "✅ ¡Host '$name' guardado en la nube!"
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) {
                    terminalOutput = "❌ Error en DB: ${e.message}"
                }
            }
        }
    }

    fun fetchMetrics() {
        isLoading = true
        terminalOutput = "Obteniendo métricas de hardware..."
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val client = getClient()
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
                val client = getClient()
                val base64Image = withTimeout(8000L) { client.getScreenFrame(TargetOs.LINUX_WAYLAND) }

                if (base64Image != "SAME_FRAME") {
                    val imageBytes = Base64.decode(base64Image, Base64.NO_WRAP)
                    val decodedBitmap = BitmapFactory.decodeByteArray(imageBytes, 0, imageBytes.size)
                    withContext(Dispatchers.Main) {
                        screenBitmap = decodedBitmap
                    }
                }

                withContext(Dispatchers.Main) {
                    terminalOutput = "✅ Pantalla capturada"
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

    fun startScreenStreaming() {
        if (isStreaming) return
        isStreaming = true
        terminalOutput = "Iniciando transmisión adaptativa (LTPO)..."

        viewModelScope.launch(Dispatchers.IO) {
            val client = getClient()

            while (isStreaming) {
                try {
                    val base64Image = withTimeout(5000L) { client.getScreenFrame(TargetOs.LINUX_WAYLAND) }

                    if (base64Image == "SAME_FRAME") {
                        // 🔋 Pantalla estática detectada: Saltamos todo el procesamiento de imagen
                        withContext(Dispatchers.Main) {
                            terminalOutput = "🔋 Streaming Adaptativo (Pantalla estática)"
                        }
                    } else {
                        val imageBytes = Base64.decode(base64Image, Base64.NO_WRAP)
                        val decodedBitmap = BitmapFactory.decodeByteArray(imageBytes, 0, imageBytes.size)

                        withContext(Dispatchers.Main) {
                            screenBitmap = decodedBitmap
                            terminalOutput = "📡 Transmitiendo... (${imageBytes.size / 1024} KB/frame)"
                        }
                    }

                    delay(60) // Evita saturar la CPU y Wayland (~16 FPS max)

                } catch (e: Exception) {
                    withContext(Dispatchers.Main) {
                        terminalOutput = "❌ Error en stream: ${e.message}"
                        isStreaming = false
                    }
                }
            }
        }
    }

    fun stopScreenStreaming() {
        isStreaming = false
        terminalOutput = "Transmisión detenida."
    }

    fun sendMouseClick(xPercent: Float, yPercent: Float, isRightClick: Boolean = false) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                val client = getClient()
                client.sendMouseClick(xPercent, yPercent, isRightClick)

                withContext(Dispatchers.Main) {
                    terminalOutput = "👆 Clic enviado en X: ${"%.2f".format(xPercent)} Y: ${"%.2f".format(yPercent)}"
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) {
                    terminalOutput = "❌ Error al hacer clic: ${e.message}"
                }
            }
        }
    }
}