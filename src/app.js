// AgentBox — Frontend Controller
// Communicates with the Rust core via Tauri invoke()

import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

let scanResult = null;
let busy = false;
let currentLang = 'en';
let apiMode = false;
let apiConfig = null;

// ---------------------------------------------------------------------------
// Tauri detection
// ---------------------------------------------------------------------------

// Detect if running inside Tauri WebView by trying an import.
// Uses the public @tauri-apps/api/core — stable, documented API.
// Returns false when running in a regular browser for dev mode.
function isTauri() {
  try {
    return typeof window !== 'undefined' &&
      window.__TAURI_INTERNALS__ !== undefined;
  } catch {
    return false;
  }
}

// Safe invoke wrapper — wraps the public `invoke` from @tauri-apps/api/core.
async function tauriInvoke(cmd, args = {}) {
  if (!isTauri()) return false;
  try {
    return await invoke(cmd, args);
  } catch (err) {
    console.error(`invoke error [${cmd}]:`, err);
    throw err;
  }
}

// ---------------------------------------------------------------------------
// i18n
// ---------------------------------------------------------------------------

const i18n = {
  en: {
    welcome_title: 'Your Local AI, One Click Away',
    welcome_desc: 'We analyze your hardware, recommend the best model, and install it for you. All local, all private.',
    welcome_privacy: '🔒 100% local — nothing leaves your computer',
    welcome_btn: 'Start Analysis →',
    scanning_title: 'Analyzing your system...',
    scan_cpu: 'Detecting CPU',
    scan_ram: 'Detecting RAM',
    scan_gpu: 'Detecting GPU',
    scan_browser: 'Detecting browser',
    scan_models: 'Checking recommended models',
    scan_retry: 'Retry Analysis',
    scan_skip: 'Skip scan — Manual Setup',
    manual_title: 'Select Your Hardware Profile',
    manual_intro: 'We couldn\'t auto-detect your hardware — or you chose manual setup. Pick the profile that best matches your computer.',
    manual_low: '🐣 Low',
    manual_mid: '⚡ Medium',
    manual_high: '🔥 High',
    manual_cpu_low: '4+ cores (Intel i5 / AMD Ryzen 3)',
    manual_cpu_mid: '6+ cores (Intel i7 / AMD Ryzen 5)',
    manual_cpu_high: '8+ cores (Intel i9 / AMD Ryzen 7)',
    manual_ram_low: '8 GB',
    manual_ram_mid: '16 GB',
    manual_ram_high: '32 GB',
    manual_vram_low: 'Integrated or < 4 GB',
    manual_vram_mid: 'Dedicated 4–8 GB',
    manual_vram_high: 'Dedicated 8+ GB',
    manual_model: 'Model',
    manual_model_low: 'Llama 3.2 3B / Qwen 2.5 4B',
    manual_model_mid: 'Mistral Nemo 12B / Qwen 2.5 7B',
    manual_model_high: 'Llama 3.1 8B / DeepSeek 14B',
    manual_pick_low: 'Select Low',
    manual_pick_mid: 'Select Medium',
    manual_pick_high: 'Select High',
    manual_back: '← Try auto-scan again',
    results_source_scan: '🔍 Auto-detected',
    results_source_manual: '👤 Manual selection',
    results_title: 'Your System',
    results_profile: 'Profile',
    spec_cpu: 'CPU',
    spec_ram: 'RAM',
    spec_gpu: 'GPU',
    spec_vram: 'VRAM',
    rec_title: 'Recommended Model',
    rec_install: 'Install →',
    browser_title: 'Detected Browser',
    results_back: '← Back to start',
    install_title: 'Installing...',
    install_ollama: 'Installing Ollama',
    install_model: 'Downloading model',
    install_config: 'Configuring privacy',
    install_finalize: 'Finalizing',
    install_starting: 'Starting...',
    install_ollama_checking: 'Checking if Ollama is already installed...',
    install_ollama_already: 'Ollama already installed',
    install_ollama_done: 'Ollama installed',
    install_ollama_downloading: 'Downloading and installing Ollama...',
    install_model_downloading: 'Downloading model (this may take several minutes)...',
    install_model_connecting: 'Downloading model — connecting...',
    install_model_progress: 'Downloading model — {speed} — {pct}%',
    install_model_done: 'Model downloaded',
    install_config_applying: 'Applying privacy configuration...',
    install_config_done: 'Privacy configured',
    install_finalizing: 'Finalizing...',
    install_finalize_done: 'Installation complete!',
    install_preparing: 'Preparing installation...',
    install_retry: 'Retry Installation',
    install_error: 'Error: {msg}',
    ready_title: 'Your Local AI is Ready!',
    ready_desc: 'St. Joan of Arc has completed the installation.',
    ready_model: 'Model:',
    ready_endpoint: 'Everything runs at localhost:11434',
    ready_telemetry: '🔒 Telemetry disabled',
    ready_launch: 'Open Local Chat',
    ready_more: 'More options',
    ready_more_webui: 'For an advanced chat interface, install Open WebUI.',
    ready_more_agents: 'For autonomous agents, explore OpenClaw and other tools.',
    ready_restart: '← Start Over',
    footer: 'St. Joan of Arc v0.1.0 — AgentBox. All local. Nothing leaves your computer.',
    status_pending: 'Pending',
    status_progress: 'In progress',
    status_done: 'Completed',
    status_error: 'Error',
    scan_cpu_done: 'CPU detected',
    scan_ram_done: 'RAM detected',
    scan_gpu_done: 'GPU detected',
    scan_browser_done: 'Browser detected',
    scan_models_done: 'Models checked',
    scan_cpu_progress: 'Detecting CPU...',
    scan_ram_progress: 'Detecting RAM...',
    scan_gpu_progress: 'Detecting GPU...',
    scan_browser_progress: 'Detecting browser...',
    scan_models_progress: 'Checking models...',
    download_speed1: '2.1 MB/s',
    download_speed2: '3.4 MB/s',
    not_detected: 'Not detected',
    unknown_profile: 'Unknown',
    // API mode translations
    mode_title: 'Choose How to Use AI',
    mode_intro: 'Your system can run local models or connect to an external API.',
    mode_local_title: 'Local AI',
    mode_local_desc: 'Install Ollama and a model on your system. Everything stays on your PC.',
    mode_local_priv: '🔒 100% private',
    mode_local_perf: '⚡ Depends on your hardware',
    mode_local_cost: '💰 No recurring cost',
    mode_local_btn: 'Use Local AI →',
    mode_local_warn: '⚠️ May be slow with your current hardware',
    mode_api_title: 'External API',
    mode_api_desc: 'Connect to DeepSeek, OpenAI, or another provider. No heavy downloads.',
    mode_api_perf: '🚀 High-performance models',
    mode_api_easy: '📦 No large downloads',
    mode_api_cost: '💳 Pay-per-use',
    mode_api_btn: 'Connect External API →',
    mode_back: '← Back to scan',
    // API config translations
    api_title: 'Configure External API',
    api_intro: 'Use your own API key to access high-performance models without local installation.',
    api_provider: 'Provider',
    api_provider_ds: 'DeepSeek',
    api_provider_oa: 'OpenAI',
    api_provider_custom: 'Custom (own URL)',
    api_url: 'API URL',
    api_key: 'API Key',
    api_key_show: 'Show',
    api_key_hide: 'Hide',
    api_model: 'Model',
    api_refresh: '↻',
    api_temp: 'Temperature',
    api_max_tokens: 'Max tokens',
    api_test: 'Test Connection',
    api_test_ok: '✅ Connection successful',
    api_test_fail: '❌ Connection failed',
    api_test_models: 'Available models:',
    api_save: 'Save and Continue →',
    api_back: '← Back',
    // Results API hint
    rec_api_hint: 'Don\'t want to download large models?',
    rec_api_btn: '☁️ Connect to External API',
    // Manual page API hint
    manual_api_hint: 'Can\'t run local models?',
    manual_api_btn: '☁️ Use External API',
    // Ready page API mode
    ready_launch_api: 'Open Chat',
    ready_edit_api: '⚙️ Change API',
    ready_api_title: 'Your External AI is Ready!',
    ready_api_desc: 'St. Joan of Arc is now configured with your external API.',
    ready_api_endpoint: 'Connected to {provider}',
    ready_api_model: 'Model:',
    ready_api_notelemetry: '☁️ Using external API — data leaves your computer',
  },
  es: {
    welcome_title: 'Tu IA local, en un clic',
    welcome_desc: 'Analizamos tu equipo, te recomendamos el mejor modelo y lo instalamos por ti. Todo local, todo privado.',
    welcome_privacy: '🔒 100% local — nada sale de tu computador',
    welcome_btn: 'Iniciar análisis →',
    scanning_title: 'Analizando tu equipo...',
    scan_cpu: 'Detectando CPU',
    scan_ram: 'Detectando memoria RAM',
    scan_gpu: 'Detectando GPU',
    scan_browser: 'Detectando navegador',
    scan_models: 'Consultando modelos recomendados',
    scan_retry: 'Reintentar análisis',
    scan_skip: 'Saltar scan — Configuración manual',
    manual_title: 'Selecciona tu perfil de hardware',
    manual_intro: 'No pudimos detectar tu hardware automáticamente — o elegiste configuración manual. Elige el perfil que más se parezca a tu equipo.',
    manual_low: '🐣 Bajo',
    manual_mid: '⚡ Medio',
    manual_high: '🔥 Alto',
    manual_cpu_low: '4+ núcleos (Intel i5 / AMD Ryzen 3)',
    manual_cpu_mid: '6+ núcleos (Intel i7 / AMD Ryzen 5)',
    manual_cpu_high: '8+ núcleos (Intel i9 / AMD Ryzen 7)',
    manual_ram_low: '8 GB',
    manual_ram_mid: '16 GB',
    manual_ram_high: '32 GB',
    manual_vram_low: 'Integrada o < 4 GB',
    manual_vram_mid: 'Dedicada 4–8 GB',
    manual_vram_high: 'Dedicada 8+ GB',
    manual_model: 'Modelo',
    manual_model_low: 'Llama 3.2 3B / Qwen 2.5 4B',
    manual_model_mid: 'Mistral Nemo 12B / Qwen 2.5 7B',
    manual_model_high: 'Llama 3.1 8B / DeepSeek 14B',
    manual_pick_low: 'Seleccionar Bajo',
    manual_pick_mid: 'Seleccionar Medio',
    manual_pick_high: 'Seleccionar Alto',
    manual_back: '← Intentar scan automático',
    results_source_scan: '🔍 Detectado automáticamente',
    results_source_manual: '👤 Selección manual',
    results_title: 'Tu equipo',
    results_profile: 'Perfil',
    spec_cpu: 'CPU',
    spec_ram: 'RAM',
    spec_gpu: 'GPU',
    spec_vram: 'VRAM',
    rec_title: 'Modelo recomendado',
    rec_install: 'Instalar →',
    browser_title: 'Navegador detectado',
    results_back: '← Volver a empezar',
    install_title: 'Instalando...',
    install_ollama: 'Instalando Ollama',
    install_model: 'Descargando modelo',
    install_config: 'Configurando privacidad',
    install_finalize: 'Finalizando',
    install_starting: 'Iniciando...',
    install_ollama_checking: 'Verificando si Ollama ya está instalado...',
    install_ollama_already: 'Ollama ya está instalado',
    install_ollama_done: 'Ollama instalado',
    install_ollama_downloading: 'Descargando e instalando Ollama...',
    install_model_downloading: 'Descargando modelo (puede tomar varios minutos)...',
    install_model_connecting: 'Descargando modelo — conectando...',
    install_model_progress: 'Descargando modelo — {speed} — {pct}%',
    install_model_done: 'Modelo descargado',
    install_config_applying: 'Aplicando configuración de privacidad...',
    install_config_done: 'Privacidad configurada',
    install_finalizing: 'Ultimando detalles...',
    install_finalize_done: '¡Instalación completa!',
    install_preparing: 'Preparando instalación...',
    install_retry: 'Reintentar instalación',
    install_error: 'Error: {msg}',
    ready_title: '¡Tu IA local está lista!',
    ready_desc: 'St. Joan of Arc ha completado la instalación.',
    ready_model: 'Modelo:',
    ready_endpoint: 'Todo corre en localhost:11434',
    ready_telemetry: '🔒 Telemetría desactivada',
    ready_launch: 'Abrir chat local',
    ready_more: 'Más opciones',
    ready_more_webui: 'Para una interfaz de chat avanzada, instala Open WebUI.',
    ready_more_agents: 'Para agentes autónomos, explora OpenClaw y otras herramientas.',
    ready_restart: '← Volver a empezar',
    footer: 'St. Joan of Arc v0.1.0 — AgentBox. Todo es local. Nada sale de tu equipo.',
    status_pending: 'Pendiente',
    status_progress: 'En progreso',
    status_done: 'Completado',
    status_error: 'Error',
    scan_cpu_done: 'CPU detectada',
    scan_ram_done: 'RAM detectada',
    scan_gpu_done: 'GPU detectada',
    scan_browser_done: 'Navegador detectado',
    scan_models_done: 'Modelos consultados',
    scan_cpu_progress: 'Detectando CPU...',
    scan_ram_progress: 'Detectando RAM...',
    scan_gpu_progress: 'Detectando GPU...',
    scan_browser_progress: 'Detectando navegador...',
    scan_models_progress: 'Consultando modelos...',
    download_speed1: '2.1 MB/s',
    download_speed2: '3.4 MB/s',
    not_detected: 'No detectada',
    unknown_profile: 'Desconocido',
    // API mode translations
    mode_title: 'Elige cómo usar la IA',
    mode_intro: 'Tu equipo puede correr modelos locales o conectar a una API externa.',
    mode_local_title: 'IA Local',
    mode_local_desc: 'Instala Ollama y un modelo en tu equipo. Todo queda en tu PC.',
    mode_local_priv: '🔒 100% privado',
    mode_local_perf: '⚡ Según tu hardware',
    mode_local_cost: '💰 Sin costo recurrente',
    mode_local_btn: 'Usar IA local →',
    mode_local_warn: '⚠️ Puede ser lento con tu hardware actual',
    mode_api_title: 'API Externa',
    mode_api_desc: 'Conecta a DeepSeek, OpenAI u otro proveedor. Sin instalación pesada.',
    mode_api_perf: '🚀 Modelos de alto rendimiento',
    mode_api_easy: '📦 Sin descargas grandes',
    mode_api_cost: '💳 Pago por uso',
    mode_api_btn: 'Conectar API externa →',
    mode_back: '← Volver al scan',
    // API config translations
    api_title: 'Configurar API externa',
    api_intro: 'Conecta tu propia API key para usar modelos de alto rendimiento sin instalación local.',
    api_provider: 'Proveedor',
    api_provider_ds: 'DeepSeek',
    api_provider_oa: 'OpenAI',
    api_provider_custom: 'Custom (URL propia)',
    api_url: 'API URL',
    api_key: 'API Key',
    api_key_show: 'Mostrar',
    api_key_hide: 'Ocultar',
    api_model: 'Modelo',
    api_refresh: '↻',
    api_temp: 'Temperatura',
    api_max_tokens: 'Max tokens',
    api_test: 'Probar conexión',
    api_test_ok: '✅ Conexión exitosa',
    api_test_fail: '❌ Conexión fallida',
    api_test_models: 'Modelos disponibles:',
    api_save: 'Guardar y continuar →',
    api_back: '← Volver',
    // Results API hint
    rec_api_hint: '¿No quieres instalar modelos grandes?',
    rec_api_btn: '☁️ Conectar a API externa',
    // Manual page API hint
    manual_api_hint: '¿Tu equipo no corre modelos locales?',
    manual_api_btn: '☁️ Usar API externa',
    // Ready page API mode
    ready_launch_api: 'Abrir Chat',
    ready_edit_api: '⚙️ Cambiar API',
    ready_api_title: '¡Tu IA Externa está lista!',
    ready_api_desc: 'St. Joan of Arc se ha configurado con tu API externa.',
    ready_api_endpoint: 'Conectado a {provider}',
    ready_api_model: 'Modelo:',
    ready_api_notelemetry: '☁️ Usando API externa — los datos salen de tu computador',
  }
};

function t(key, replacements = {}) {
  let val = i18n[currentLang]?.[key] || i18n.en[key] || key;
  for (const [k, v] of Object.entries(replacements)) val = val.replace(`{${k}}`, v);
  return val;
}

function applyTranslations() {
  document.querySelectorAll('[data-i18n]').forEach(el => {
    const key = el.getAttribute('data-i18n');
    if (key) el.textContent = t(key);
  });
  const footer = document.querySelector('footer .small');
  if (footer) footer.textContent = t('footer');
  document.documentElement.lang = currentLang;
}

function switchLang(lang) {
  if (lang === currentLang) return;
  currentLang = lang;
  applyTranslations();
  document.querySelectorAll('.lang-btn').forEach(btn => {
    const isActive = btn.dataset.lang === lang;
    btn.classList.toggle('lang-active', isActive);
    btn.setAttribute('aria-pressed', String(isActive));
  });
  // Re-apply select option translations (they have data-i18n but <option> doesn't auto-update via textContent)
  document.querySelectorAll('#api-provider option').forEach(opt => {
    const key = opt.getAttribute('data-i18n');
    if (key) opt.textContent = t(key);
  });

  if (scanResult) {
    const vs = document.querySelector('.step.visible');
    if (vs?.id === 'step-results') renderResults(scanResult);
    else if (vs?.id === 'step-ready') {
      if (apiMode && apiConfig) {
        document.getElementById('ready-title').textContent = t('ready_api_title');
        document.querySelector('#step-ready > p:first-of-type').textContent = t('ready_api_desc');
        document.getElementById('ready-model').textContent = t('ready_api_model') + ' ' + (apiConfig.model || '—');
        document.getElementById('ready-endpoint').innerHTML = t('ready_api_endpoint', { provider: apiConfig.provider });
        document.getElementById('ready-telemetry').textContent = t('ready_api_notelemetry');
      } else {
        const rm = document.getElementById('ready-model');
        if (rm) rm.textContent = `${t('ready_model')} ${scanResult?.recommended_model?.name || '—'}`;
      }
    } else if (vs?.id === 'step-mode-picker') {
      afterScan();
    }
  }
}

// ---------------------------------------------------------------------------
// UI helpers
// ---------------------------------------------------------------------------

function showStep(id) {
  const el = document.getElementById(id);
  if (!el) return console.error('showStep: unknown id', id);
  document.querySelectorAll('.step').forEach(s => s.classList.remove('visible'));
  el.classList.add('visible');
  const h = el.querySelector('h1, h2, h3');
  if (h) { h.setAttribute('tabindex', '-1'); h.focus({ preventScroll: true }); }
}

function setProgress(id, status, labelKey, replacements = {}) {
  const item = document.getElementById(id);
  if (!item) return;
  const dot = item.querySelector('.status');
  const textEl = item.querySelector('.step-label');
  const statusMap = { '✅': '✅', '⏳': '⏳', '❌': '❌', '⬜': '⬜' };
  if (dot) dot.textContent = statusMap[status] || '⬜';
  if (labelKey && textEl) {
    textEl.textContent = t(labelKey, replacements);
    const statusType = status === '✅' ? 'done' : status === '⏳' ? 'progress' : status === '❌' ? 'error' : 'pending';
    item.setAttribute('aria-label', `${t('status_' + statusType)}: ${textEl.textContent}`);
  }
}

function updateProgressBar(pct) {
  const bar = document.getElementById('progress-bar');
  if (bar) { bar.style.width = `${pct}%`; bar.setAttribute('aria-valuenow', String(Math.round(pct))); }
}

function resetProgressSteps(prefix) {
  document.querySelectorAll(`[id^="${prefix}-"]`).forEach(el => {
    const dot = el.querySelector('.status');
    const textEl = el.querySelector('.step-label');
    if (dot) dot.textContent = '⬜';
    if (textEl) el.setAttribute('aria-label', `${t('status_pending')}: ${textEl.textContent}`);
  });
}

function forceReset() {
  busy = false;
  document.querySelectorAll('button').forEach(b => b.disabled = false);
}

// ---------------------------------------------------------------------------
// Tauri event listeners (progress from Rust backend)
// ---------------------------------------------------------------------------

let activeUnlisteners = [];

async function subscribeInstallEvents() {
  // Clean up any previous listeners
  for (const unsub of activeUnlisteners) {
    try { unsub(); } catch { /* ignore */ }
  }
  activeUnlisteners = [];

  try {
    const u1 = await listen('install-progress', (event) => {
      const { step, status, progress } = event.payload;
      updateProgressBar(progress * 100);
    });
    activeUnlisteners.push(u1);

    const u2 = await listen('model-download-progress', (event) => {
      try {
        const data = typeof event.payload === 'string' ? JSON.parse(event.payload) : event.payload;
        if (data.total > 0) {
          const pct = 25 + (data.completed / data.total) * 50;
          updateProgressBar(Math.min(pct, 75));
          document.getElementById('install-status-text').textContent =
            t('install_model_progress', {
              speed: formatBytesPerSec(data.completed),
              pct: Math.round((data.completed / data.total) * 100)
            });
        }
      } catch { /* non-JSON line, skip */ }
    });
    activeUnlisteners.push(u2);
  } catch (err) {
    console.warn('Failed to subscribe to Tauri events:', err);
  }
}

function formatBytesPerSec(bytes) {
  if (bytes < 1024) return `${bytes} B/s`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB/s`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB/s`;
}

// ---------------------------------------------------------------------------
// Scan
// ---------------------------------------------------------------------------

async function startScan() {
  try {
    busy = true;
    document.getElementById('btn-scan').disabled = true;

    showStep('step-scanning');
    document.getElementById('btn-retry-scan').classList.add('hidden');
    resetProgressSteps('progress');

    // Try real Tauri scan first; fall back to simulation
    if (isTauri()) {
      await realscan();
    } else {
      await simulateScan();
      scanResult = buildMockResult();
    }

    if (!scanResult) throw new Error('Scan returned no result');
    afterScan();
  } catch (err) {
    console.error('Scan error:', err);
    // Mark any step still in progress as errored
    ['progress-cpu', 'progress-ram', 'progress-gpu', 'progress-browser', 'progress-models'].forEach(id => {
      const dot = document.getElementById(id)?.querySelector('.status');
      if (dot && dot.textContent === '⏳') dot.textContent = '❌';
    });
    // Show error on the scan status text
    const statusEl = document.getElementById('scan-error-text');
    if (statusEl) statusEl.textContent = t('install_error', { msg: err.message || String(err) });
    document.getElementById('btn-retry-scan').classList.remove('hidden');
  } finally {
    busy = false;
    document.getElementById('btn-scan').disabled = false;
  }
}

async function realscan() {
  setProgress('progress-cpu', '⏳', 'scan_cpu_progress');

  // Step 1: detect CPU (local, fast via sysinfo)
  await simStep('progress-cpu', 300, 'scan_cpu_done');

  // Step 2: detect RAM
  setProgress('progress-ram', '⏳', 'scan_ram_progress');
  await wait(200);
  setProgress('progress-ram', '✅', 'scan_ram_done');

  // Step 3: detect GPU (might be slow due to nvidia-smi)
  setProgress('progress-gpu', '⏳', 'scan_gpu_progress');
  await wait(200);
  setProgress('progress-gpu', '✅', 'scan_gpu_done');

  // Step 4: detect browser
  setProgress('progress-browser', '⏳', 'scan_browser_progress');
  await wait(200);
  setProgress('progress-browser', '✅', 'scan_browser_done');

  // Step 5: call full scan_system command (hardware + browser + model table)
  setProgress('progress-models', '⏳', 'scan_models_progress');
  await wait(100);

  // The full scan: detects hardware + browser + fetches model table
  // The backend returns profile_label directly — no JS-side mapping needed
  scanResult = await tauriInvoke('scan_system');
  await wait(300);

  setProgress('progress-models', '✅', 'scan_models_done');
}

async function simulateScan() {
  await simStep('progress-cpu', 400, 'scan_cpu_done');
  await simStep('progress-ram', 400, 'scan_ram_done');
  await simStep('progress-gpu', 800, 'scan_gpu_done');
  await simStep('progress-browser', 500, 'scan_browser_done');
  await simStep('progress-models', 600, 'scan_models_done');
}

async function simStep(id, ms, doneKey) {
  const progressKey = id.replace('progress-', 'scan_') + '_progress';
  setProgress(id, '⏳', progressKey);
  await wait(ms);
  setProgress(id, '✅', doneKey);
}

function buildMockResult() {
  return {
    hardware: {
      cpu_name: 'AMD Ryzen 7 5800X',
      cpu_cores: 8, ram_gb: 32.0,
      gpu_name: 'NVIDIA RTX 4070', vram_gb: 12.0,
      profile: { label: () => currentLang === 'es' ? 'Prosumer GPU' : 'Prosumer GPU' }
    },
    browser: {
      name: 'Brave', compatible: true,
      privacy_rating: currentLang === 'es' ? 'Alta' : 'High',
      notes: currentLang === 'es'
        ? 'Brave es una excelente opción para el ecosistema de IA local.'
        : 'Brave is an excellent choice for the local AI ecosystem.'
    },
    recommended_model: {
      name: 'Mistral Nemo 12B',
      ollama_tag: 'mistral-nemo:12b-instruct-2407-q4_K_M',
      size_gb: 7.5, tokens_per_sec: 35,
      notes: currentLang === 'es'
        ? 'Respuesta fluida, ideal para uso diario'
        : 'Fast responses, ideal for daily use'
    }
  };
}

// ---------------------------------------------------------------------------
// Manual Profile Definitions
// ---------------------------------------------------------------------------

const MANUAL_PROFILES = {
  low: {
    hardware: {
      cpu_name: 'Intel i5 / AMD Ryzen 3',
      cpu_cores: 4,
      ram_gb: 8.0,
      gpu_name: 'Integrated GPU',
      vram_gb: 0,
      profile: { label: () => currentLang === 'es' ? '🐣 Bajo' : '🐣 Low' }
    },
    browser: {
      name: '—',
      compatible: true,
      privacy_rating: currentLang === 'es' ? 'Alta' : 'High',
      notes: currentLang === 'es' ? 'Selección manual.' : 'Manual selection.'
    },
    recommended_model: {
      name: 'Llama 3.2 3B',
      ollama_tag: 'llama3.2:3b',
      size_gb: 2.0,
      tokens_per_sec: 20,
      notes: currentLang === 'es' ? 'Ligero, funciona sin GPU dedicada' : 'Lightweight, works without dedicated GPU'
    }
  },
  mid: {
    hardware: {
      cpu_name: 'Intel i7 / AMD Ryzen 5',
      cpu_cores: 6,
      ram_gb: 16.0,
      gpu_name: 'Dedicated GPU (4-8 GB VRAM)',
      vram_gb: 6.0,
      profile: { label: () => currentLang === 'es' ? '⚡ Medio' : '⚡ Medium' }
    },
    browser: {
      name: '—',
      compatible: true,
      privacy_rating: currentLang === 'es' ? 'Alta' : 'High',
      notes: currentLang === 'es' ? 'Selección manual.' : 'Manual selection.'
    },
    recommended_model: {
      name: 'Mistral Nemo 12B',
      ollama_tag: 'mistral-nemo:12b-instruct-2407-q4_K_M',
      size_gb: 7.5,
      tokens_per_sec: 35,
      notes: currentLang === 'es' ? 'Fluido para uso diario, buena calidad' : 'Smooth for daily use, good quality'
    }
  },
  high: {
    hardware: {
      cpu_name: 'Intel i9 / AMD Ryzen 7',
      cpu_cores: 8,
      ram_gb: 32.0,
      gpu_name: 'Dedicated GPU (8+ GB VRAM)',
      vram_gb: 12.0,
      profile: { label: () => currentLang === 'es' ? '🔥 Alto' : '🔥 High' }
    },
    browser: {
      name: '—',
      compatible: true,
      privacy_rating: currentLang === 'es' ? 'Alta' : 'High',
      notes: currentLang === 'es' ? 'Selección manual.' : 'Manual selection.'
    },
    recommended_model: {
      name: 'Llama 3.1 8B',
      ollama_tag: 'llama3.1:8b',
      size_gb: 4.7,
      tokens_per_sec: 50,
      notes: currentLang === 'es' ? 'Máxima calidad y velocidad' : 'Maximum quality and speed'
    }
  }
};

function getManualResult(profileKey) {
  scanResult = MANUAL_PROFILES[profileKey];
  if (apiMode) {
    showApiConfig('step-manual-select');
  } else {
    renderResults(scanResult, 'manual');
  }
}

function renderResults(result, source) {
  // result.hardware may come from Rust backend (profile_label) or from
  // manual/mock profiles (profile.label() helper). Handle both.
  const h = result.hardware;
  let profileLabel;
  if (h.profile_label) {
    // From Rust backend
    profileLabel = h.profile_label;
  } else if (typeof h.profile?.label === 'function') {
    // From manual/mock profile
    profileLabel = h.profile.label();
  } else {
    profileLabel = h.profile?.label || t('unknown_profile');
  }

  document.getElementById('result-cpu').textContent = `${h.cpu_name} (${h.cpu_cores} ${currentLang === 'es' ? 'núcleos' : 'cores'})`;
  document.getElementById('result-ram').textContent = `${h.ram_gb.toFixed(1)} GB`;
  document.getElementById('result-gpu').textContent = h.gpu_name || t('not_detected');
  document.getElementById('result-vram').textContent = h.vram_gb > 0 ? `${h.vram_gb.toFixed(1)} GB` : t('not_detected');

  const badge = document.getElementById('profile-badge');
  badge.textContent = `${t('results_profile')}: ${profileLabel}`;
  badge.className = 'profile-badge';

  const modeBadge = document.getElementById('results-mode-badge');
  modeBadge.textContent = source === 'manual' ? t('results_source_manual') : t('results_source_scan');
  modeBadge.className = source === 'manual' ? 'results-mode-badge mode-manual' : 'results-mode-badge mode-auto';

  const m = result.recommended_model;
  document.getElementById('rec-model-name').textContent = m.name;
  document.getElementById('rec-size').textContent = `${m.size_gb} GB`;
  document.getElementById('rec-speed').textContent = `~${m.tokens_per_sec} ${currentLang === 'es' ? 'tokens/seg' : 'tokens/sec'}`;
  document.getElementById('rec-notes').textContent = m.notes || '';
  document.getElementById('result-browser').textContent = `${result.browser.name} — ${currentLang === 'es' ? 'Privacidad' : 'Privacy'}: ${result.browser.privacy_rating}`;
  document.getElementById('result-browser-notes').textContent = result.browser.notes;

  scanResult = result;
  showStep('step-results');
}

// ---------------------------------------------------------------------------
// Install
// ---------------------------------------------------------------------------

async function startInstall() {
  try {
    busy = true;
    document.getElementById('btn-install').disabled = true;

    // Subscribe to Tauri progress events before starting
    await subscribeInstallEvents();

    showStep('step-installing');
    document.getElementById('btn-retry-install').classList.add('hidden');
    document.getElementById('install-status-text').textContent = t('install_preparing');
    resetProgressSteps('install');
    updateProgressBar(0);

    // --- Ollama ---
    setProgress('install-ollama', '⏳', 'install_ollama');
    updateProgressBar(5);

    const ollamaInstalled = isTauri() ? await tauriInvoke('check_ollama') : false;
    if (ollamaInstalled) {
      document.getElementById('install-status-text').textContent = t('install_ollama_already');
      await wait(800);
      setProgress('install-ollama', '✅', 'install_ollama_done');
    } else {
      document.getElementById('install-status-text').textContent = t('install_ollama_downloading');
      if (isTauri()) {
        await tauriInvoke('install_ollama');
      } else {
        // Dev mode: simulate
        await wait(2000);
      }
      setProgress('install-ollama', '✅', 'install_ollama_done');
    }
    updateProgressBar(25);

    // --- Download model ---
    setProgress('install-model', '⏳', 'install_model');
    document.getElementById('install-status-text').textContent = t('install_model_downloading');
    if (isTauri() && scanResult?.recommended_model?.ollama_tag) {
      await tauriInvoke('download_model', { ollamaTag: scanResult.recommended_model.ollama_tag });
    } else {
      await simulateDownload();
    }
    setProgress('install-model', '✅', 'install_model_done');
    updateProgressBar(75);

    // --- Configure privacy ---
    setProgress('install-config', '⏳', 'install_config');
    document.getElementById('install-status-text').textContent = t('install_config_applying');
    if (isTauri()) {
      await tauriInvoke('configure_privacy');
    } else {
      await wait(600);
    }
    setProgress('install-config', '✅', 'install_config_done');
    updateProgressBar(90);

    // --- Finalize ---
    setProgress('install-ready', '⏳', 'install_finalize');
    document.getElementById('install-status-text').textContent = t('install_finalizing');
    await wait(400);
    setProgress('install-ready', '✅', 'install_finalize_done');
    updateProgressBar(100);

    const rm = document.getElementById('ready-model');
    if (rm) rm.textContent = `${t('ready_model')} ${scanResult?.recommended_model?.name || '—'}`;

    setTimeout(() => { showStep('step-ready'); busy = false; document.getElementById('btn-install').disabled = false; }, 600);
  } catch (err) {
    console.error('Install error:', err);
    const msg = err?.message || err?.toString() || 'Unknown error';
    document.getElementById('install-status-text').textContent = t('install_error', { msg });
    document.getElementById('btn-retry-install').classList.remove('hidden');
    ['install-ollama', 'install-model', 'install-config', 'install-ready'].forEach(sid => {
      const item = document.getElementById(sid);
      const dot = item?.querySelector('.status');
      if (dot && dot.textContent === '⏳') setProgress(sid, '❌');
    });
    busy = false;
    document.getElementById('btn-install').disabled = false;
  }
}

async function simulateDownload() {
  document.getElementById('install-status-text').textContent = t('install_model_downloading');
  for (let i = 1; i <= 10; i++) {
    await wait(300);
    const pct = 25 + (i / 10) * 50;
    updateProgressBar(Math.min(pct, 75));
    if (i === 2) document.getElementById('install-status-text').textContent = t('install_model_connecting');
    else if (i === 4) document.getElementById('install-status-text').textContent = t('install_model_progress', { speed: t('download_speed1'), pct: 40 });
    else if (i === 7) document.getElementById('install-status-text').textContent = t('install_model_progress', { speed: t('download_speed2'), pct: 70 });
  }
}

function wait(ms) { return new Promise(r => setTimeout(r, ms)); }

// ---------------------------------------------------------------------------
// API external logic
// ---------------------------------------------------------------------------

/// Default URL for each provider
const PROVIDER_URLS = {
  DeepSeek: 'https://api.deepseek.com',
  OpenAI: 'https://api.openai.com/v1',
  Custom: '',
};

const PROVIDER_MODELS = {
  DeepSeek: 'deepseek-chat',
  OpenAI: 'gpt-4o-mini',
  Custom: '',
};

/// Populate API form with saved config or defaults
async function setupApiForm() {
  const saved = isTauri() ? await tauriInvoke('load_api_config') : null;

  if (saved) {
    apiConfig = saved;
    document.getElementById('api-provider').value = saved.provider || 'DeepSeek';
    document.getElementById('api-url').value = saved.api_url || '';
    document.getElementById('api-key').value = saved.api_key || '';
    document.getElementById('api-model').value = saved.model || '';
    document.getElementById('api-temperature').value = saved.temperature ?? 0.7;
    document.getElementById('api-max-tokens').value = saved.max_tokens ?? 2048;
  } else {
    const provider = document.getElementById('api-provider').value;
    document.getElementById('api-url').value = PROVIDER_URLS[provider] || '';
    document.getElementById('api-model').value = PROVIDER_MODELS[provider] || '';
    document.getElementById('api-temperature').value = 0.7;
    document.getElementById('api-max-tokens').value = 2048;
  }
}

/// Gather current form values into an ApiConfig object
function gatherApiConfig() {
  const provider = document.getElementById('api-provider').value;
  let apiUrl = document.getElementById('api-url').value.trim();
  // Strip trailing slash
  if (apiUrl.endsWith('/')) apiUrl = apiUrl.slice(0, -1);
  // For OpenAI, ensure /v1 is appended
  if (provider === 'OpenAI' && !apiUrl.endsWith('/v1')) {
    apiUrl = apiUrl.replace(/\/?$/, '/v1');
  }

  return {
    provider,
    api_url: apiUrl,
    api_key: document.getElementById('api-key').value.trim(),
    model: document.getElementById('api-model').value.trim(),
    temperature: parseFloat(document.getElementById('api-temperature').value) || 0.7,
    max_tokens: parseInt(document.getElementById('api-max-tokens').value, 10) || 2048,
    custom_headers: null,
    system_prompt: null,
  };
}

/// Test the API connection and show result
async function testApiConnection() {
  const config = gatherApiConfig();
  if (!config.api_key) {
    document.getElementById('api-test-result').textContent = '❌ ' + t('api_test_fail');
    document.getElementById('api-test-detail').textContent = 'API key is required';
    document.getElementById('api-test-detail').classList.remove('hidden');
    return;
  }

  const btn = document.getElementById('btn-test-api');
  const resultEl = document.getElementById('api-test-result');
  const detailEl = document.getElementById('api-test-detail');
  btn.disabled = true;
  resultEl.textContent = '⏳ Testing...';
  detailEl.classList.add('hidden');

  try {
    const models = isTauri()
      ? await tauriInvoke('test_api_connection', { config })
      : [config.model || 'deepseek-chat'];

    resultEl.textContent = '✅ ' + t('api_test_ok');
    if (models && models.length > 0) {
      detailEl.textContent = t('api_test_models') + ' ' + models.join(', ');
      detailEl.classList.remove('hidden');
    }
  } catch (err) {
    resultEl.textContent = '❌ ' + t('api_test_fail');
    detailEl.textContent = err.message || String(err);
    detailEl.classList.remove('hidden');
  } finally {
    btn.disabled = false;
  }
}

/// Refresh model list from the provider
async function refreshApiModels() {
  const config = gatherApiConfig();
  if (!config.api_key) return;

  const btn = document.getElementById('btn-refresh-models');
  btn.disabled = true;

  try {
    const models = isTauri()
      ? await tauriInvoke('list_remote_models', { config })
      : [];

    if (models && models.length > 0) {
      // Only update if the current model field is empty or matches a known default
      const modelInput = document.getElementById('api-model');
      if (!modelInput.value || Object.values(PROVIDER_MODELS).includes(modelInput.value)) {
        // Pick first that isn't too weird (skip non-chat models like embeddings)
        const chatModel = models.find(m => !m.includes('embedding') && !m.includes('davinci')) || models[0];
        if (chatModel) modelInput.value = chatModel;
      }
    }
  } catch (err) {
    console.warn('Failed to refresh models:', err);
  } finally {
    btn.disabled = false;
  }
}

/// Save API config and transition to ready
async function saveApiAndContinue() {
  const config = gatherApiConfig();
  if (!config.api_key) {
    document.getElementById('api-test-result').textContent = '❌ ' + t('api_test_fail');
    return;
  }

  try {
    if (isTauri()) {
      await tauriInvoke('save_api_config', { config });
    }
    apiConfig = config;
    apiMode = true;
    showReadyApi();
  } catch (err) {
    document.getElementById('api-test-result').textContent = '❌ ' + (err.message || String(err));
  }
}

/// Show ready page in API mode
function showReadyApi() {
  const provider = apiConfig.provider || 'API';
  document.getElementById('ready-title').textContent = t('ready_api_title');
  // The ready_desc text is shared, update via data-i18n re-render approach:
  // We'll just set textContent directly after the title for clarity
  document.querySelector('#step-ready > p:first-of-type').textContent = t('ready_api_desc');
  document.getElementById('ready-model').textContent = t('ready_api_model') + ' ' + (apiConfig.model || '—');
  document.getElementById('ready-endpoint').innerHTML = t('ready_api_endpoint', { provider });
  document.getElementById('ready-telemetry').textContent = t('ready_api_notelemetry');

  document.getElementById('ready-local-actions').classList.add('hidden');
  document.getElementById('ready-api-actions').classList.remove('hidden');

  showStep('step-ready');
}

// ---------------------------------------------------------------------------
// Mode Picker logic
// ---------------------------------------------------------------------------

/// After scan, decide whether to show mode picker or go straight to results
function afterScan() {
  if (!scanResult) return;

  const hw = scanResult.hardware;
  const isLowEnd = hw.vram_gb < 2 && hw.ram_gb < 12;

  // Show the low-end warning if applicable
  const warnEl = document.getElementById('mode-local-warning');
  if (isLowEnd) {
    warnEl.classList.remove('hidden');
  } else {
    warnEl.classList.add('hidden');
  }

  // Render system summary on the mode picker
  document.getElementById('mode-summary-cpu').textContent = hw.cpu_name || '—';
  document.getElementById('mode-summary-ram').textContent = hw.ram_gb?.toFixed(1) + ' GB' || '—';
  document.getElementById('mode-summary-gpu').textContent = hw.gpu_name || t('not_detected');
  document.getElementById('mode-summary-vram').textContent = hw.vram_gb > 0 ? hw.vram_gb.toFixed(1) + ' GB' : t('not_detected');

  showStep('step-mode-picker');
}

/// Go to results (local mode)
function chooseLocalMode() {
  apiMode = false;
  renderResults(scanResult, 'scan');
}

/// Go to API config (API mode)
function chooseApiMode() {
  apiMode = true;
  showApiConfig();
}

// ---------------------------------------------------------------------------
// API Navigation helpers
// ---------------------------------------------------------------------------

function showApiConfig(backStep) {
  // Store where to go back
  document.getElementById('btn-back-api').dataset.back = backStep || 'step-mode-picker';
  setupApiForm();
  document.getElementById('api-test-result').textContent = '';
  document.getElementById('api-test-detail').classList.add('hidden');
  showStep('step-api-config');
}

// ---------------------------------------------------------------------------
// Wire DOM events
// ---------------------------------------------------------------------------

function $on(id, fn) {
  const el = document.getElementById(id);
  if (!el) return console.error(`Missing element: #${id}`);
  el.addEventListener('click', fn);
}

$on('btn-scan', () => { forceReset(); startScan(); });
$on('btn-retry-scan', () => { forceReset(); startScan(); });

// Skip scan → manual profile selection
$on('btn-skip-scan', () => {
  forceReset();
  resetProgressSteps('progress');
  showStep('step-manual-select');
});

// Back from manual selection → scan again
$on('btn-back-scan', () => {
  forceReset();
  showStep('step-scanning');
});

// Profile pick buttons (delegated via event listeners on table)
document.querySelectorAll('.profile-pick-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    const profile = btn.dataset.profile;
    if (profile && MANUAL_PROFILES[profile]) {
      getManualResult(profile);
    }
  });
});

// Manual page → API config
$on('btn-manual-to-api', () => {
  apiMode = true;
  showApiConfig('step-manual-select');
});

// Results → API config
$on('btn-results-to-api', () => {
  apiMode = true;
  showApiConfig('step-results');
});

// Mode picker
$on('btn-mode-local', () => chooseLocalMode());
$on('btn-mode-api', () => chooseApiMode());
$on('btn-back-mode', () => { showStep('step-scanning'); });

// API config
$on('btn-test-api', () => testApiConnection());
$on('btn-refresh-models', () => refreshApiModels());
$on('btn-toggle-key', () => {
  const input = document.getElementById('api-key');
  const btn = document.getElementById('btn-toggle-key');
  const isPassword = input.type === 'password';
  input.type = isPassword ? 'text' : 'password';
  btn.textContent = t(isPassword ? 'api_key_hide' : 'api_key_show');
});
$on('btn-save-api', () => saveApiAndContinue());
$on('btn-back-api', () => {
  // Restore results if coming from results, manual, or mode-picker
  const back = document.getElementById('btn-back-api').dataset.back || 'step-mode-picker';
  if (back === 'step-results' && scanResult) {
    showStep('step-results');
  } else if (back === 'step-manual-select') {
    showStep('step-manual-select');
  } else {
    showStep('step-mode-picker');
  }
});

// Provider selector changes URL/model defaults
document.getElementById('api-provider').addEventListener('change', function() {
  const val = this.value;
  document.getElementById('api-url').value = PROVIDER_URLS[val] || '';
  if (val !== 'Custom') {
    document.getElementById('api-model').value = PROVIDER_MODELS[val] || '';
  }
  // Clear previous test results
  document.getElementById('api-test-result').textContent = '';
  document.getElementById('api-test-detail').classList.add('hidden');
});

// API ready page actions
$on('btn-open-chat', () => {
  // Open a chat page — for now just alert; in future this could open a chat UI
  alert(`Connected to ${apiConfig.provider}. Model: ${apiConfig.model}`);
});
$on('btn-edit-api', () => {
  showApiConfig('step-ready');
});

$on('btn-install', () => { forceReset(); startInstall(); });
$on('btn-retry-install', () => {
  document.getElementById('btn-retry-install').disabled = true;
  forceReset(); startInstall();
});
$on('btn-back-results', () => { forceReset(); scanResult = null; showStep('step-welcome'); });
$on('btn-restart', () => {
  scanResult = null;
  apiConfig = null;
  apiMode = false;
  updateProgressBar(0);
  resetProgressSteps('install');
  resetProgressSteps('progress');
  document.getElementById('install-status-text').textContent = t('install_starting');
  document.getElementById('ready-local-actions').classList.remove('hidden');
  document.getElementById('ready-api-actions').classList.add('hidden');
  forceReset();
  showStep('step-welcome');
});
$on('btn-launch', () => window.open('http://localhost:11434', '_blank'));
$on('btn-lang-en', () => switchLang('en'));
$on('btn-lang-es', () => switchLang('es'));

// ---------------------------------------------------------------------------
// Init
// ---------------------------------------------------------------------------

applyTranslations();
showStep('step-welcome');
