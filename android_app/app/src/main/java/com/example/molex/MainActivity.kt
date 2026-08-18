package com.example.molex

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

// IMPORTANTE: Asegúrate de que el paquete de molex_core.kt coincida o expórtalo aquí
import uniffi.molex_core.*

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background
                ) {
                    MolexTestScreen()
                }
            }
        }
    }
}

@Composable
fun MolexTestScreen() {
    val coroutineScope = rememberCoroutineScope()

    // Variables de estado
    // ¡Nota que puse la IP correcta por defecto para ahorrarte tiempo!
    var host by remember { mutableStateOf("192.168.100.131") }
    var username by remember { mutableStateOf("daniel") }
    var password by remember { mutableStateOf("") }
    var terminalOutput by remember { mutableStateOf("Esperando acción...") }
    var isLoading by remember { mutableStateOf(false) }

    Column(modifier = Modifier.padding(16.dp)) {
        Text("MOLEX MVP Tester", style = MaterialTheme.typography.headlineMedium)
        Spacer(modifier = Modifier.height(16.dp))

        OutlinedTextField(
            value = host,
            onValueChange = { host = it },
            label = { Text("IP de Gentoo") },
            modifier = Modifier.fillMaxWidth()
        )
        OutlinedTextField(
            value = username,
            onValueChange = { username = it },
            label = { Text("Usuario") },
            modifier = Modifier.fillMaxWidth()
        )
        OutlinedTextField(
            value = password,
            onValueChange = { password = it },
            label = { Text("Contraseña") },
            modifier = Modifier.fillMaxWidth()
        )

        Spacer(modifier = Modifier.height(24.dp))

        Button(
            onClick = {
                isLoading = true
                terminalOutput = "Buscando servidor en $host..."

                coroutineScope.launch(Dispatchers.IO) {
                    try {
                        val profile = ServerProfile(
                            host = host,
                            port = 22u,
                            username = username,
                            password = password,
                            privateKey = null
                        )
                        val client = MolexClient(profile)
                        val cmd = "mkdir -p /home/daniel/molex_test/EXITO_DESDE_ANDROID && echo 'Carpeta creada con éxito en el servidor'"

                        // ⏱️ EL DETECTOR DE FALLOS: Si tarda más de 5 segundos, se cancela y lanza error
                        val result = kotlinx.coroutines.withTimeout(5000L) {
                            client.executeCommand(cmd)
                        }

                        withContext(Dispatchers.Main) {
                            terminalOutput = "✅ $result"
                            isLoading = false
                        }

                    } catch (e: kotlinx.coroutines.TimeoutCancellationException) {
                        // 🛑 Atrapamos el Timeout específicamente
                        withContext(Dispatchers.Main) {
                            terminalOutput = "❌ Error: Tiempo de espera agotado. Verifica que la IP sea correcta y que tu PC no tenga el firewall bloqueando el puerto 22."
                            isLoading = false
                        }
                    } catch (e: Exception) {
                        withContext(Dispatchers.Main) {
                            terminalOutput = "❌ Error: ${e.message}"
                            isLoading = false
                        }
                    }
                }
            },
            modifier = Modifier.fillMaxWidth().height(60.dp),
            enabled = !isLoading
        ) {
            Text(if (isLoading) "Enviando comando..." else "TESTEAR MOTOR")
        }

        Spacer(modifier = Modifier.height(16.dp))
        Text(terminalOutput, style = MaterialTheme.typography.bodyLarge)
    }
}