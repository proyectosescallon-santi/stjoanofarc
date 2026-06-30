# St. Joan of Arc — AgentBox

IA local para todos. Instalación inteligente, detección de hardware, privacidad por defecto.

*Nombrado en honor a Juana de Arco — la mejor comandante militar de la historia.*

## ¿Qué es?

St. Joan of Arc (AgentBox) automatiza la instalación y configuración de IA local en tu computador. Detecta tu hardware, recomienda el modelo óptimo, instala Ollama, descarga el modelo y te deja listo para chatear.

## Stack

- **Core**: Rust (Tauri 2)
- **Frontend**: Vanilla JS + Vite
- **Detección HW**: sysinfo crate + comandos nativos (NVIDIA, macOS, Linux)
- **Backend IA**: Ollama
- **Tabla de modelos**: Remota (JSON en GitHub) con fallback embebido

## Estado

MVP en desarrollo. Compilación exitosa — interfaz gráfica funcional, detección de hardware y modelo operativa.

## Licencia

MIT
