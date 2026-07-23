# ⚜️ St. Joan of Arc

**Your Local AI, One Click Away.**
*Named after Joan of Arc — the greatest military commander in history.*

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Tauri 2](https://img.shields.io/badge/built%20with-Tauri%202-ffc131)](https://v2.tauri.app)
[![Ollama](https://img.shields.io/badge/ollama-powered-5c5cff)](https://ollama.ai)

---

St. Joan of Arc is a desktop app that removes every excuse to start using local AI. It scans your machine, recommends the best model for your hardware, downloads and installs everything automatically, and gets you chatting right away.

**100% free.** No usage limits, no subscriptions, no data leaving your computer.

---

## ✨ Features

| Feature | What it means |
|---|---|
| 🔍 **Hardware scan** | Detects CPU, RAM, GPU, and VRAM — no manual setup needed |
| 🎯 **Model recommendation** | Tells you exactly which AI model fits your machine |
| 🤖 **One-click install** | Downloads and installs Ollama (the AI engine) automatically |
| 📥 **Model download** | Pulls the recommended model with a live progress bar |
| 🔒 **Privacy-first** | Binds everything to localhost, no network exposure |
| 💬 **Local chat UI** | Clean chat interface with history and conversation management |
| ☁️ **Or use the cloud** | Optionally connect to DeepSeek, OpenAI, or any compatible API |
| 🌐 **English & Español** | Detects your system language and adapts the UI |

---

## 📦 How It Works

```
Your machine → St. Joan of Arc scans the hardware
                  ↓
         Recommends: "With this setup I'd suggest model X"
                  ↓
         Downloads and installs Ollama automatically
                  ↓
         Pulls model X (with a progress bar)
                  ↓
         Start chatting — all local, all private.
```

### Hardware Profiles (for the curious)

| Profile | Typical Hardware | Recommended Model |
|---|---|---|
| 💻 **CPU only** | No dedicated GPU / Intel integrated | Phi-3 Mini (~2.5 GB) |
| 🎮 **Standard GPU** | NVIDIA GTX/RTX 6 GB+, AMD 6 GB+ | Qwen 3 8B (~4.7 GB) |
| 🚀 **Powerful GPU** | NVIDIA RTX 8 GB+, Apple Silicon 16 GB+ | Mistral Nemo 12B (~7.5 GB) |
| ⚡ **Power user** | NVIDIA RTX 16 GB+, Apple Silicon 48 GB+ | Qwen 3 32B (~20 GB) |

Don't worry about any of this — the app figures it out on its own.

---

## 🚀 Installation

### Option 1: Download the installer *(coming soon)*

Once ready, grab the installer from [Releases](https://github.com/proyectosescallon-santi/stjoanofarc/releases), run it, and you're done.

### Option 2: Build from source

```bash
git clone https://github.com/proyectosescallon-santi/stjoanofarc.git
cd stjoanofarc

npm install
npm run tauri dev    # Development mode
npm run tauri build  # Production build
```

### System Requirements

- **Windows 10/11**, **macOS 13+**, or **Linux**
- **4 GB RAM minimum** (8 GB or more recommended)
- **10 GB free disk space** for AI models

---

## 🛡️ Privacy (this matters)

St. Joan of Arc exists so your data stays *yours*:

- ✅ **100% local by default** — AI runs on your machine, not in the cloud
- ✅ **No telemetry** — zero analytics, zero tracking, zero phone-home
- ✅ **Ollama bound to localhost** — not exposed on your network
- ✅ **Open source** — MIT licensed, inspect every line
- ✅ **Free forever** — no message limits, no premium tiers, no surprises

> *"I am not afraid... I was born to do this."* — Joan of Arc

---

## 🌐 Cloud API Mode

If you ever want to try larger cloud-hosted models, the app also supports:

- **DeepSeek**
- **OpenAI**
- **Any OpenAI-compatible API** (Groq, Together, vLLM, etc.)

Pick "External API" during setup, enter your key, and you're good to go. The key stays on your machine.

---

## 🧪 Project Status

**MVP — Under active development**

| Component | Status |
|---|---|
| Hardware detection | ✅ Done |
| Model recommendation | ✅ Done |
| Ollama install (Windows) | ✅ Done |
| Ollama install (macOS) | ✅ Done |
| Ollama install (Linux) | ✅ Done |
| Model download | ✅ Done |
| Local chat | ✅ Done |
| External API mode | ✅ Done |
| Privacy configuration | ✅ Done |
| English & Spanish | ✅ Done |
| Auto-installer (.exe/.dmg) | 🔜 Coming soon |

### Notes

- The first launch takes a few seconds to scan your hardware
- AI models range from 1 GB to 20 GB — download time depends on your internet speed
- Ollama is required (the app installs it for you)

---

## 🤝 Contributing

If you like the project and want to help, you're welcome.

1. Fork the repo
2. Create a branch (`git checkout -b feat/awesome-idea`)
3. Commit your changes
4. Open a Pull Request

Or even simpler: open an *issue* with what you'd like to see.

---

## 📜 License

MIT — use it, modify it, share it. [View license](LICENSE).

---

## 🙏 Thanks

- **Joan of Arc** — for being the original fire
- **Ollama** — the local AI engine that makes all this possible
- **Tauri** — for making web-powered desktop apps magical
- **Every open-source model** — Phi-3, Qwen, Mistral, Gemma — for democratizing AI

---

<p align="center">
  <sub>Built with 🦀 Rust + ⚡ Vite + 🖤 by people who believe AI should be yours.</sub>
</p>

## 🌎 También en español

¿Prefieres leer en español? [**Lee el README en español aquí.**](README.es.md)
