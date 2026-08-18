# Molex 🚇

Molex es una herramienta de administración remota de alto rendimiento orientada a sistemas Linux, Windows y macOS, diseñada con una arquitectura cliente-servidor nativa y encriptada.

El núcleo (Backend) está escrito 100% en **Rust**, aprovechando `tokio` y `russh` para conexiones SSH seguras. Este motor se compila cruzadamente (Cross-Compilation) y se expone como una librería C-FFI mediante **UniFFI** hacia un Frontend móvil nativo construido en **Kotlin / Jetpack Compose** para Android.

## 🏗️ Arquitectura del Repositorio (Monorepo)

* `/core`: Contiene el motor base en Rust (Multiplexación SSH, Túneles TCP, Captura de Pantalla nativa y Telemetría).
* `/android_app`: Aplicación cliente nativa para Android (UI en Jetpack Compose).
* `/bindings`: Código Kotlin autogenerado que actúa como puente FFI.
* `/jniLibs`: Librerías dinámicas `.so` compiladas para arquitecturas móviles (ARM64).

## 🚀 Estado Actual: MVP Móvil Completado ✅

El motor base de Rust se comunica bidireccionalmente de manera exitosa con la interfaz de Android.
* **Motor Asíncrono & FFI Síncrono:** Arquitectura multihilo segura basada en Tokio, inyectando un `Runtime` al vuelo para no bloquear a Kotlin.
* **Autenticación Híbrida:** Soporte para contraseñas y llaves criptográficas (ed25519/RSA).
* **Ejecución de Shell & Telemetría:** Ejecución de comandos remotos y lectura de métricas de hardware (`/proc`).
* **Transmisión de Pantalla (Core):** Captura nativa y codificación en Base64 adaptada para Wayland (Niri), X11, macOS y Windows.
* **Port Forwarding:** Túneles TCP bidireccionales concurrentes.

## 🗺️ Roadmap de Desarrollo

### Fase 1: Integración de Features Base (Próximo paso)
- [ ] **Dashboard Funcional:** Actualizar la UI temporal en Android para consumir los endpoints de `get_system_metrics()` y `get_screen_frame()`.
- [ ] **Prueba de Captura:** Renderizar el primer frame estático del escritorio (Base64 a Bitmap) en la pantalla del teléfono.

### Fase 2: Control Remoto Multiplataforma (Screen Streaming & Input)
- [ ] **Transmisión Continua:** Implementar un bucle de solicitud de frames asíncrono para lograr un *streaming* fluido desde el servidor hacia el móvil.
- [ ] **Interacción Táctil:** Capturar eventos en Compose (toques, deslizamientos) y enviarlos como comandos al servidor para controlar el mouse/teclado de forma remota.
- [ ] **Pruebas Multi-OS:** Validar la visualización e interacción tanto en entorno Windows (PC de la universidad) como en Linux Wayland (Laptop personal).

### Fase 3: El Guardián del Túnel (Background Services)
- [ ] **Servicio Persistente:** Envolver el cliente de Rust en un `Foreground Service` de Android para evitar que el sistema cierre el túnel TCP cuando la app pasa a segundo plano.
- [ ] **Enrutamiento Local:** Validar el acceso a servicios locales remotos desde el navegador del celular.
### Fase 4: Seguridad y Persistencia
- [ ] **Gestor de Perfiles:** Guardar IPs, usuarios y llaves SSH de forma segura utilizando el `Android Keystore`.

<LeftMouse>## 🚀 Estado Actual: UI Base y MVP Móvil Completado ✅

El motor base de Rust se comunica bidireccionalmente de manera exitosa con la interfaz de Android.
* **Motor Asíncrono & FFI Síncrono:** Arquitectura multihilo segura basada en Tokio, inyectando un `Runtime` al vuelo para no bloquear a Kotlin.
* **Autenticación Híbrida:** Soporte para contraseñas y llaves criptográficas (ed25519/RSA).
* **Transmisión de Pantalla (Core):** Captura nativa y codificación en Base64 adaptada para Wayland (Niri), X11, macOS y Windows.
* **Arquitectura Android (MVVM):** Interfaz modular con Jetpack Compose Navigation, barra inferior (Bottom Navigation) y un Gestor de Sesiones SSH en memoria.

## 🗺️ Roadmap de Desarrollo

### Fase 1: Integración de Features Base (Completada en UI) ✅
- [x] **Dashboard Funcional:** Migración a arquitectura MVVM.
- [x] **Gestor de Sesiones (Volátil):** Creación y almacenamiento en estado de múltiples perfiles de servidores SSH.
- [ ] **Prueba de Captura Completa:** Renderizar los frames estáticos decodificados dentro de la nueva pestaña "Pantalla".

### Fase 2: Control Remoto Multiplataforma (Screen Streaming & Input) (En Progreso ⏳)
- [ ] **Transmisión Continua:** Implementar un bucle de solicitud de frames asíncrono para lograr un *streaming* fluido desde el servidor hacia el móvil.
- [ ] **Interacción Táctil:** Capturar eventos en Compose (toques, deslizamientos) y enviarlos como comandos al servidor para controlar el mouse/teclado de forma remota.
- [ ] **Pruebas Multi-OS:** Validar la visualización e interacción tanto en entorno Windows (PC de la universidad) como en Linux Wayland (Laptop personal).

## 🚀 Estado Actual: UI Base y MVP Móvil Completado ✅

El motor base de Rust se comunica bidireccionalmente de manera exitosa con la interfaz de Android.
* **Motor Asíncrono & FFI Síncrono:** Arquitectura multihilo segura basada en Tokio, inyectando un `Runtime` al vuelo para no bloquear a Kotlin.
* **Autenticación Híbrida:** Soporte para contraseñas y llaves criptográficas (ed25519/RSA).
* **Transmisión de Pantalla (Core):** Captura nativa y codificación en Base64 adaptada para Wayland (Niri), X11, macOS y Windows.
* **Arquitectura Android (MVVM):** Interfaz modular con Jetpack Compose Navigation, barra inferior (Bottom Navigation) y un Gestor de Sesiones SSH en memoria.


