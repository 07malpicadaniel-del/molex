package com.example.molex.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.navigation.NavController
import com.example.molex.MolexViewModel

@Composable
fun SessionsScreen(viewModel: MolexViewModel, navController: NavController) {
    Scaffold(
        floatingActionButton = {
            FloatingActionButton(onClick = { navController.navigate("login") }) {
                Icon(Icons.Default.Add, contentDescription = "Nueva Sesión")
            }
        }
    ) { paddingValues ->
        Column(modifier = Modifier.padding(paddingValues).padding(16.dp).fillMaxSize()) {
            Text("Hosts Guardados", style = MaterialTheme.typography.headlineMedium)
            Spacer(modifier = Modifier.height(16.dp))

            if (viewModel.savedSessions.isEmpty()) {
                Text("No hay conexiones guardadas. Presiona '+' para crear una.")
            } else {
                LazyColumn {
                    items(viewModel.savedSessions) { session ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 8.dp)
                                .clickable {
                                    // Al tocar, cargamos los datos y saltamos a la pantalla remota
                                    viewModel.connectToSession(session)
                                    navController.navigate("remote")
                                },
                            elevation = CardDefaults.cardElevation(defaultElevation = 4.dp)
                        ) {
                            Column(modifier = Modifier.padding(16.dp)) {
                                Text(session.name, style = MaterialTheme.typography.titleLarge)
                                Text("${session.user}@${session.host}", style = MaterialTheme.typography.bodyMedium)
                            }
                        }
                    }
                }
            }
        }
    }
}