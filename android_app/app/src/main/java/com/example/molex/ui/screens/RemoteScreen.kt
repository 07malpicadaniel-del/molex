package com.example.molex.ui.screens

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import com.example.molex.MolexViewModel

@Composable
fun RemoteScreen(viewModel: MolexViewModel) {
    Column(
        modifier = Modifier.fillMaxSize(),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center
    ) {
        Text("Transmisión de Pantalla", style = MaterialTheme.typography.headlineMedium)
        // Aquí vivirá el bucle de Streaming y el PointerInput para los toques
    }
}