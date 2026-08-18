package com.example.molex.ui.screens

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import com.example.molex.MolexViewModel

@Composable
fun MetricsScreen(viewModel: MolexViewModel) {
    Column(
        modifier = Modifier.fillMaxSize(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center
    ) {
        Text("Pantalla de Métricas", style = MaterialTheme.typography.headlineMedium)
        // Aquí conectaremos getSystemMetrics() después
    }
}