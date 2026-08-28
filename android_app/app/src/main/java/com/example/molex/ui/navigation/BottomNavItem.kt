package com.example.molex.ui.navigation

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Code
import androidx.compose.material.icons.filled.DesktopMac
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Storage
import androidx.compose.ui.graphics.vector.ImageVector

sealed class BottomNavItem(var title: String, var icon: ImageVector, var route: String) {
    object Sessions : BottomNavItem(title = "Sesiones", Icons.Default.Storage, route = "sessions")
    object Metrics : BottomNavItem(title = "Métricas", Icons.Default.Info, route = "metrics")
    object Remote : BottomNavItem(title = "Pantalla", Icons.Default.DesktopMac, route = "remote")
    object Terminal : BottomNavItem(title = "Terminal", Icons.Default.Code, route = "terminal")
}