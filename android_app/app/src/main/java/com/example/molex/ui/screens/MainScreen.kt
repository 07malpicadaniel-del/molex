package com.example.molex.ui.screens

import androidx.compose.foundation.layout.padding
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.lifecycle.viewmodel.compose.viewModel
import com.example.molex.MolexViewModel
import com.example.molex.ui.navigation.BottomNavItem

@Composable
fun MainScreen(viewModel: MolexViewModel = viewModel()) {
    val navController = rememberNavController()

    Scaffold(
        bottomBar = { BottomNavigationBar(navController) }
    ) { innerPadding ->
        NavHost(
            navController = navController,
            startDestination = BottomNavItem.Sessions.route, // 🚀 Iniciamos en Sesiones
            modifier = Modifier.padding(innerPadding)
        ) {
            // Aquí enlazamos cada ruta con su pantalla correcta
            composable(BottomNavItem.Sessions.route) { SessionsScreen(viewModel, navController) }
            composable("login") { LoginScreen(viewModel, navController) }
            composable(BottomNavItem.Metrics.route) { MetricsScreen(viewModel) }
            composable(BottomNavItem.Remote.route) { RemoteScreen(viewModel) }
            composable(BottomNavItem.Terminal.route) { TerminalScreen(viewModel) }
        }
    }
}

@Composable
fun BottomNavigationBar(navController: NavHostController) {
    val items = listOf(
        BottomNavItem.Sessions, // 🚀 Añadimos Sesiones a la barra
        BottomNavItem.Metrics,
        BottomNavItem.Remote,
        BottomNavItem.Terminal
    )

    NavigationBar {
        val navBackStackEntry by navController.currentBackStackEntryAsState()
        val currentRoute = navBackStackEntry?.destination?.route

        items.forEach { item ->
            NavigationBarItem(
                icon = { Icon(imageVector = item.icon, contentDescription = item.title) },
                label = { Text(text = item.title) },
                selected = currentRoute == item.route,
                onClick = {
                    navController.navigate(item.route) {
                        popUpTo(navController.graph.startDestinationId) { saveState = true }
                        launchSingleTop = true
                        restoreState = true
                    }
                }
            )
        }
    }
}