# ⚜️ St. Joan of Arc

**IA local, a un clic de distancia.**
*Nombrado en honor a Juana de Arco — la comandante militar más grande de la historia.*

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Tauri 2](https://img.shields.io/badge/built%20with-Tauri%202-ffc131)](https://v2.tauri.app)
[![Ollama](https://img.shields.io/badge/ollama-powered-5c5cff)](https://ollama.ai)

---

St. Joan of Arc es una aplicación de escritorio que te saca todas las excusas para empezar a usar inteligencia artificial local. Escanea tu computadora, te dice qué modelo de IA le queda mejor a tu equipo, lo descarga e instala todo automáticamente, y te deja chateando al toque.

**100% gratis.** Sin límites de uso, sin suscripciones, sin enviar tus datos a ningún lado.

---

## ✨ ¿Qué hace?

| Esto... | ...significa que |
|---|---|
| 🔍 **Escanea tu compu** | Detecta procesador, RAM, GPU y VRAM sin que toques nada |
| 🎯 **Te recomienda un modelo** | Te dice exactamente qué IA le queda bien a tu máquina |
| 🤖 **Instala todo solo** | Descarga e instala Ollama (el motor de IA) automáticamente |
| 📥 **Baja el modelo** | Trae el modelo de IA recomendado mientras ves el progreso |
| 🔒 **Todo privado** | Configura todo para que no se exponga en tu red |
| 💬 **Chat local** | Interfaz linda para chatear, con historial y manejo de conversaciones |
| ☁️ **O también con la nube** | Si querés, podés conectarlo a DeepSeek, OpenAI o cualquier API similar |
| 🌐 **En español o inglés** | Detecta el idioma de tu sistema y se adapta |

---

## 📦 Cómo funciona

```
Tu compu → St. Joan of Arc escanea el hardware
              ↓
       Te dice: "Con esta máquina te recomiendo el modelo X"
              ↓
       Descarga e instala Ollama automáticamente
              ↓
       Trae el modelo X (con barra de progreso)
              ↓
       ¡A chatear! Todo local, todo privado.
```

### Perfiles de hardware (para los curiosos)

| Perfil | Hardware típico | Modelo recomendado |
|---|---|---|
| 💻 **Solo CPU** | Sin GPU dedicada / Intel integrada | Phi-3 Mini (~2.5 GB) |
| 🎮 **GPU normal** | NVIDIA GTX/RTX 6 GB+, AMD 6 GB+ | Qwen 3 8B (~4.7 GB) |
| 🚀 **GPU potente** | NVIDIA RTX 8 GB+, Apple Silicon 16 GB+ | Mistral Nemo 12B (~7.5 GB) |
| ⚡ **Power user** | NVIDIA RTX 16 GB+, Apple Silicon 48 GB+ | Qwen 3 32B (~20 GB) |

No hace falta que entendás nada de esto — la app lo decide sola.

---

## 🚀 Cómo instalarlo

### Opción 1: Descargar el instalador *(próximamente)*

Cuando esté listo, solo descargás el instalador de [Releases](https://github.com/proyectosescallon-santi/stjoanofarc/releases), lo ejecutás y listo.

### Opción 2: Desde el código (para los que se animan)

```bash
# Clonás el proyecto
git clone https://github.com/proyectosescallon-santi/stjoanofarc.git
cd stjoanofarc

# Instalás las dependencias
npm install

# Lo ejecutás en modo desarrollo
npm run tauri dev

# O lo compilás para usarlo
npm run tauri build
```

### ¿Qué necesitás en tu PC?

- **Windows 10 u 11**, **macOS 13+** o **Linux**
- **4 GB de RAM como mínimo** (8 GB o más es mejor)
- **10 GB de espacio libre** para los modelos de IA

---

## 🛡️ Privacidad (esto es lo importante)

St. Joan of Arc existe para que **tus datos sean tuyos**:

- ✅ **100% local por defecto** — la IA corre en tu máquina, no en la nube
- ✅ **Sin telemetría** — cero analytics, cero rastreo, cero avisos a casa
- ✅ **Ollama atado a localhost** — no se expone en tu red
- ✅ **Código abierto** — licencia MIT, podés revisar cada línea
- ✅ **Gratis para siempre** — sin límites de mensajes, sin cuentas premium, sin sorpresas

> *"No tengo miedo... nací para esto."* — Juana de Arco

---

## 🌐 ¿Y si quiero usar la nube igual?

Si en algún momento querés probar modelos más grandes en la nube, la app también permite conectarse a:

- **DeepSeek**
- **OpenAI**
- **Cualquier API que hable el mismo idioma** (Groq, Together, vLLM, etc.)

Elegís "External API" durante la configuración, ponés tu clave, y listo. La clave se guarda solo en tu compu.

---

## 🧪 Estado del proyecto

**MVP — En desarrollo activo**

| Componente | Estado |
|---|---|
| Detección de hardware | ✅ Listo |
| Recomendación de modelo | ✅ Listo |
| Instalación de Ollama (Windows) | ✅ Listo |
| Instalación de Ollama (macOS) | ✅ Listo |
| Instalación de Ollama (Linux) | ✅ Listo |
| Descarga de modelos | ✅ Listo |
| Chat local | ✅ Listo |
| Modo API externa | ✅ Listo |
| Configuración de privacidad | ✅ Listo |
| Español e inglés | ✅ Listo |
| Instalador automático (.exe/.dmg) | 🔜 Próximamente |

### Cosas a tener en cuenta

- La primera vez que abras la app, va a tardar unos segundos escaneando tu hardware
- Los modelos de IA pesan entre 1 GB y 20 GB — la descarga puede llevar un rato dependiendo de tu internet
- Necesitás tener Ollama (la app se encarga de instalarlo)

---

## 🤝 ¿Querés contribuir?

Si te copa el proyecto y querés ayudar, bienvenido.

1. Hacé un fork del repo
2. Creá una rama (`git checkout -b feat/idea-genial`)
3. Subí tus cambios
4. Abrí un Pull Request

Más fácil: abrí un *issue* contando qué te gustaría ver.

---

## 📜 Licencia

MIT — podés usarlo, modificarlo, compartirlo. [Ver licencia](LICENSE).

---

## 🙏 Gracias a

- **Juana de Arco** — por ser el fuego original
- **Ollama** — el motor de IA local que hace todo esto posible
- **Tauri** — por hacer que las apps de escritorio con tecnología web sean mágicas
- **Todos los modelos open-source** — Phi-3, Qwen, Mistral, Gemma — por democratizar la IA

---

<p align="center">
  <sub>Hecho con 🦀 Rust + ⚡ Vite + 🖤 por gente que cree que la IA debería ser tuya.</sub>
</p>

## 🌎 Also in English

Prefer English? [**Read the English README here.**](README.md)
