# Molex 🚇

Molex es una herramienta de administración remota de alto rendimiento orientada a sistemas Linux, diseñada con una arquitectura cliente-servidor nativa. 

El núcleo (Backend) está escrito 100% en **Rust** aprovechando `tokio` para asincronía extrema y `russh` para conexiones SSH seguras de bajo nivel. Este motor se expone como una librería dinámica C-FFI mediante **UniFFI** para su futura integración con interfaces móviles (Kotlin/Android).

## 🚀 Estado de la Arquitectura (Core)

### Implementado ✅
* **Motor Asíncrono:** Arquitectura multihilo segura basada en Tokio.
* **Handshake SSH:** Autenticación inicial y gestión de perfiles de conexión.
* **Ejecución de Shell (Fase 1):** Multiplexación de canales para ejecución de comandos remotos (`stdout/stderr`).
* **Local Port Forwarding (Fase 2):** Túneles TCP bidireccionales concurrentes utilizando `Arc<Mutex<T>>` para compartir la sesión matriz sin bloqueos.

### En Desarrollo 🚧
* **Autenticación por Llaves (Fase 3):** Soporte para identidades ed25519/RSA.
* **Transmisión de Pantalla (Fase 4):** Integración con el compositor Wayland (Niri) para captura remota de *frames*.
* **Endpoints de Telemetría (Fase 5):** Lectura directa de `/proc` para monitoreo de hardware.
* **Generación UniFFI:** Script `build.rs` para compilar los *bindings* automáticos hacia Kotlin.
