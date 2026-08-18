package com.example.molex.ui.screens

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.navigation.NavController
import com.example.molex.MolexViewModel

@Composable
fun LoginScreen(viewModel: MolexViewModel, navController: NavController) {
    var sessionName by remember { mutableStateOf("Mi PC (Arch Linux)") }

    Column(modifier = Modifier.padding(16.dp).fillMaxSize()) {
        Text("Nueva Conexión SSH", style = MaterialTheme.typography.headlineMedium)
        Spacer(modifier = Modifier.height(16.dp))

        OutlinedTextField(value = sessionName, onValueChange = { sessionName = it }, label = { Text("Nombre de la Máquina") }, modifier = Modifier.fillMaxWidth())
        OutlinedTextField(value = viewModel.host, onValueChange = { viewModel.host = it }, label = { Text("IP Servidor") }, modifier = Modifier.fillMaxWidth())
        OutlinedTextField(value = viewModel.username, onValueChange = { viewModel.username = it }, label = { Text("Usuario") }, modifier = Modifier.fillMaxWidth())
        OutlinedTextField(value = viewModel.password, onValueChange = { viewModel.password = it }, label = { Text("Contraseña") }, modifier = Modifier.fillMaxWidth())

        Spacer(modifier = Modifier.height(24.dp))

        Button(
            onClick = {
                // Guardamos en la lista y saltamos al control remoto
                viewModel.saveAndConnect(sessionName)
                navController.navigate("remote") {
                    popUpTo("sessions") // Evita que el botón "Atrás" regrese al Login
                }
            },
            modifier = Modifier.fillMaxWidth().height(50.dp)
        ) {
            Text("Guardar y Conectar")
        }
    }
}