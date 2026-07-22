# ⚜️ St. Joan of Arc — AgentBox

**Local AI, one click away.**  
*Named in honor of Joan of Arc — the greatest military commander in history.*

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Tauri 2](https://img.shields.io/badge/built%20with-Tauri%202-ffc131)](https://v2.tauri.app)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)](https://www.rust-lang.org)
[![Ollama](https://img.shields.io/badge/ollama-powered-5c5cff)](https://ollama.ai)

---

**AgentBox** (codename: *St. Joan of Arc*) is a cross-platform desktop app that scans your hardware, recommends the best local AI model for your machine, installs everything automatically, and provides a private chat interface — all running 100% locally.

No data leaves your computer. No cloud subscriptions. No telemetry.

---

## ✨ Features

| Feature | Description |
|---|---|
| 🔍 **Smart Hardware Scan** | Detects CPU, RAM, GPU, and VRAM — no manual config needed |
| 🎯 **Model Recommendations** | Matches your hardware to the optimal LLM from a curated table |
| 🤖 **One-Click Ollama Install** | Downloads and installs Ollama automatically (Win/macOS/Linux) |
| 📥 **Model Auto-Download** | Pulls your recommended model via `ollama pull` with progress tracking |
| 🔒 **Privacy-First Config** | Binds Ollama to `127.0.0.1` — not exposed on your network |
| 💬 **Local Chat Interface** | Full-featured chat with sidebar history, conversation management |
| ☁️ **External API Mode** | Optional OpenAI/DeepSeek/Custom API support for cloud models |
| 🌐 **i18n Ready** | Built-in English and Spanish (extensible) |
| 🧹 **No Telemetry** | Zero tracking, zero analytics, zero phoning home |

---

## 📦 How It Works

```
┌─────────────────────────────────────────────────┐
│                  AgentBox                        │
│  ┌────────────┐   ┌──────────────────────────┐  │
│  │  Hardware   │   │      Chat Interface      │  │
│  │  Detection  │   │                          │  │
│  │  ↓          │   │  ┌──────────────────┐    │  │
│  │  Model      │   │  │  Ollama (local)   │    │  │
│  │  Selection  │ → │  │  or External API  │    │  │
│  │  ↓          │   │  └──────────────────┘    │  │
│  │  Install    │   │                          │  │
│  │  (Ollama +  │   │  Privacy: 127.0.0.1      │  │
│  │   Model)    │   │  Data: never leaves      │  │
│  └────────────┘   └──────────────────────────┘  │
│                   Rust + Tauri 2                │
└─────────────────────────────────────────────────┘
```

### Hardware Profiles

Your machine is classified into one of four tiers:

| Profile | Typical Hardware | Recommended Models | RAM/VRAM |
|---|---|---|---|
| 💻 **CPU Only** | No dedicated GPU / Intel integrated | Phi-3 Mini (2.5 GB), Qwen 2.5 1.5B (1.2 GB) | ≥ 8 GB RAM |
| 🎮 **Consumer GPU** | NVIDIA GTX/RTX 6 GB+, AMD 6 GB+ | Qwen 3 8B (4.7 GB) | ≥ 16 GB RAM |
| 🚀 **Prosumer GPU** | NVIDIA RTX 8 GB+, AMD 12 GB+, Apple Silicon 16 GB+ | Mistral Nemo 12B (7.5 GB), Gemma 4 12B (6.9 GB) | ≥ 24 GB RAM |
| ⚡ **Power User** | NVIDIA RTX 16 GB+, Apple Silicon 48 GB+ | Qwen 3 14B (9 GB), Qwen 3 32B (20 GB) | ≥ 32 GB RAM |

---

## 🚀 Quick Start

### Prerequisites

- **Windows 10/11**, **macOS 13+**, or **Linux** (x86_64 or aarch64)
- **4 GB RAM minimum** (8 GB+ recommended)
- **10 GB free disk** for model storage

### Pre-built Binaries *(coming soon)*

Download the latest release for your platform from the [Releases](https://github.com/proyectosescallon-santi/stjoanofarc/releases) page.

### Build from Source

```bash
# Clone the repo
git clone https://github.com/proyectosescallon-santi/stjoanofarc.git
cd stjoanofarc

# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

### System Dependencies

**Windows:** You'll need the [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) runtime (included in Windows 10 1803+).

**macOS:** Xcode CLI tools (`xcode-select --install`).

**Linux:**
```bash
# Debian/Ubuntu
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libssl-dev libayatana-appindicator3-dev librsvg2-dev

# Fedora
sudo dnf install webkit2gtk4.1-devel openssl-devel

# Arch
sudo pacman -S webkit2gtk-4.1
```

---

## 🧩 Architecture

```
st-joan-of-arc/
├── src/                          # Frontend (Vanilla JS + Vite)
│   ├── index.html                # Main HTML (welcome, scan, chat steps)
│   ├── style.css                 # Dark-themed UI styles
│   └── app.js                    # Main app logic (i18n, Tauri IPC, chat)
├── src-tauri/                    # Backend (Rust)
│   └── src/
│       ├── main.rs               # Entry point
│       ├── lib.rs                # Tauri builder, command registration
│       ├── commands.rs           # All Tauri commands (scan, install, chat, etc.)
│       ├── hardware.rs           # Hardware detection (sysinfo, nvidia-smi, WMIC, lspci)
│       ├── models.rs             # Model table (remote fetch with embedded fallback)
│       ├── api_provider.rs       # External API client (OpenAI-compatible)
│       └── browser.rs            # Default browser detection
├── scripts/
│   └── colab/                    # Google Colab notebooks (server deployment)
└── package.json                  # Vite + Tauri CLI config
```

### Key Design Decisions

- **Vanilla JS** — No framework overhead. The app has two states (setup wizard + chat), which maps cleanly to step-based vanilla DOM manipulation.
- **Tauri 2** — Native performance, tiny binary size (~5 MB), full Rust backend.
- **Embedded model table fallback** — If the remote model table is unreachable, the app falls back to a bundled JSON file. No network dependency at runtime.
- **Hardware profiles are Rust-enforced** — The classification logic lives in Rust, not JavaScript. The frontend receives the pre-computed profile and recommended model.

---

## 🌐 External API Mode

AgentBox also supports cloud LLMs via OpenAI-compatible APIs:

1. Select "External API" during setup
2. Choose your provider (DeepSeek, OpenAI, or Custom)
3. Enter your API key and model name
4. Test the connection — AgentBox validates the endpoint and lists available models

Supported providers:
- **DeepSeek** — `deepseek-chat`, `deepseek-reasoner`
- **OpenAI** — `gpt-4o`, `gpt-4o-mini`, etc.
- **Custom** — Any OpenAI-compatible endpoint (vLLM, Together, Groq, etc.)

API configuration is stored locally in the app data directory — never transmitted anywhere.

---

## 🛡️ Privacy

This is the core mission of St. Joan of Arc:

- ✅ **100% local by default** — Ollama runs on your machine, models are downloaded once
- ✅ **No telemetry** — Zero analytics, zero crash reporters, zero tracking
- ✅ **Ollama bound to localhost** — `OLLAMA_HOST=127.0.0.1:11434` is configured automatically
- ✅ **API key stored locally** — Never sent outside your computer except to the provider you choose
- ✅ **Open source** — MIT Licensed. You can audit every line of code.

> *"I am not afraid... I was born to do this."* — Joan of Arc

---

## ⚙️ Configuration

### Model Table

The model recommendations are sourced from a remote JSON file at:
```
https://raw.githubusercontent.com/SantiT/agentbox-model-table/main/models.json
```

If the remote is unreachable, a bundled fallback ships with the app (`src-tauri/model_table_fallback.json`).

### Supported Languages

The interface currently supports:
- **🇬🇧 English** (default)
- **🇪🇸 Español**

Language is auto-detected from the system locale and can be toggled in-app.

---

## 🧪 Status

**MVP — Active Development**

| Component | Status |
|---|---|
| Hardware detection | ✅ Complete |
| Model recommendation | ✅ Complete |
| Ollama install (Win) | ✅ Complete |
| Ollama install (macOS) | ✅ Complete |
| Ollama install (Linux) | ✅ Complete |
| Model download | ✅ Complete |
| Local chat | ✅ Complete |
| External API mode | ✅ Complete |
| Privacy config | ✅ Complete |
| i18n (EN/ES) | ✅ Complete |
| Browser detection | ✅ Complete |
| Google Colab deployment | ✅ Scripts added |
| Pre-built binaries | 🔜 Coming soon |

### Known Limitations

- Requires Ollama to be installed (handled automatically)
- Model download times depend on model size and internet speed (1–20 GB)
- First launch may take a few seconds for hardware detection

---

## 🤝 Contributing

Contributions are welcome! Since this is an early-stage project, please open an issue first to discuss what you'd like to change.

1. Fork the repository
2. Create a feature branch (`git checkout -b feat/amazing-idea`)
3. Commit your changes (`git commit -m 'feat: add amazing idea'`)
4. Push to the branch (`git push origin feat/amazing-idea`)
5. Open a Pull Request

### Development Tips

```bash
# Frontend-only dev (faster, no Tauri)
npm run dev

# Full Tauri dev (requires Rust toolchain)
npm run tauri dev

# Build release
npm run tauri build
```

---

## 📜 License

MIT — see [LICENSE](LICENSE).

---

## 🙏 Credits

- **Joan of Arc** — For being the original fire that inspired this project
- **Ollama** — The incredible local AI runtime that powers the backend
- **Tauri** — For making native desktop apps with web tech feel like magic
- **All the open-source LLMs** — Phi-3, Qwen, Mistral, Gemma — making local AI accessible to everyone

---

<p align="center">
  <sub>Built with 🦀 Rust + ⚡ Vite + 🖤 by people who believe AI should be yours.</sub>
</p>
