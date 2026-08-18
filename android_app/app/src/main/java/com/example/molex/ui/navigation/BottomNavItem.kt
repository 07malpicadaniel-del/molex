package com.example.molex.ui.navigation

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Code
import androidx.compose.material.icons.filled.DesktopMac
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Storage // NUEVO ÍCONO
import androidx.compose.ui.graphics.vector.ImageVector

sealed class BottomNavItem(var title: String, var icon: ImageVector, var route: String) {
    object Sessions : BottomNavItem("Sesiones", Icons.Default.Storage, "sessions") // NUEVA PESTAÑA
    object Metrics : BottomNavItem("Métricas", Icons.Default.Info, "metrics")
    object Remote : BottomNavItem("Pantalla", Icons.Default.DesktopMac, "remote")
    object Terminal : BottomNavItem("Terminal", Icons.Default.Code, "terminal")
}