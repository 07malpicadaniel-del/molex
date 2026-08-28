package com.example.molex.ui.screens

import android.app.Activity
import android.content.pm.ActivityInfo
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.example.molex.MolexViewModel

@Composable
fun RemoteScreen(viewModel: MolexViewModel) {
    val context = LocalContext.current
    val activity = context as? Activity

    var scale by remember { mutableFloatStateOf(1f) }
    var offsetX by remember { mutableFloatStateOf(0f) }
    var offsetY by remember { mutableFloatStateOf(0f) }

    DisposableEffect(Unit) {
        activity?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
        viewModel.startScreenStreaming()
        onDispose {
            viewModel.stopScreenStreaming()
            activity?.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        }
    }

    // El Box ahora solo es un contenedor negro, ya no bloquea gestos
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color.Black),
        contentAlignment = Alignment.Center
    ) {
        if (viewModel.screenBitmap != null) {
            Image(
                bitmap = viewModel.screenBitmap!!.asImageBitmap(),
                contentDescription = "Escritorio Remoto",
                contentScale = ContentScale.FillBounds,
                modifier = Modifier
                    .fillMaxWidth()
                    .aspectRatio(16f / 9f) // Proporción estricta para tu monitor
                    .graphicsLayer(
                        scaleX = scale,
                        scaleY = scale,
                        translationX = offsetX,
                        translationY = offsetY
                    )
                    // 1. Capa de Zoom y Paneo
                    .pointerInput(Unit) {
                        detectTransformGestures { _, pan, zoom, _ ->
                            scale = (scale * zoom).coerceIn(1f, 5f)
                            val maxX = (size.width * (scale - 1)) / 2
                            val maxY = (size.height * (scale - 1)) / 2
                            offsetX = (offsetX + pan.x).coerceIn(-maxX, maxX)
                            offsetY = (offsetY + pan.y).coerceIn(-maxY, maxY)
                        }
                    }
                    // 2. Capa de Clics (Ahora conviven en el mismo Modifier sin estorbarse)
                    .pointerInput(Unit) {
                        detectTapGestures(
                            onTap = { offset ->
                                val xPercent = offset.x / size.width.toFloat()
                                val yPercent = offset.y / size.height.toFloat()
                                viewModel.sendMouseClick(xPercent, yPercent, isRightClick = false)
                            },
                            onLongPress = { offset ->
                                val xPercent = offset.x / size.width.toFloat()
                                val yPercent = offset.y / size.height.toFloat()
                                viewModel.sendMouseClick(xPercent, yPercent, isRightClick = true)
                            }
                        )
                    }
            )
        } else {
            CircularProgressIndicator(color = MaterialTheme.colorScheme.primary)
        }

        // Telemetría
        Text(
            text = viewModel.terminalOutput,
            color = Color.Green,
            style = MaterialTheme.typography.labelSmall,
            modifier = Modifier
                .align(Alignment.BottomStart)
                .padding(16.dp)
                .background(Color.Black.copy(alpha = 0.6f))
                .padding(4.dp)
        )
    }
}