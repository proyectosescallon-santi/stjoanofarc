#!/usr/bin/env python3
"""
setup_colab.py — St. Joan of Arc (AgentBox) Colab Automation Script
====================================================================
Persistent setup for Google Colab environments.
Combines Gist-based bootstrap with Drive-based persistence.

Usage:
    !wget -O setup_colab.py <gist-url>/raw/setup_colab.py
    !python setup_colab.py

Phases:
  1. Detect / mount Google Drive
  2. Load secrets (DEEPSEEK_KEY, GITHUB_TOKEN)
  3. Install system deps + OpenClaw + Omnigent (if not present)
  4. Clone/update st-joan-of-arc repo
  5. Write openclaw.json config
  6. Run audit pipeline
  7. Save results to Drive
"""

import os
import sys
import json
import shutil
import subprocess
import time
from pathlib import Path
from datetime import datetime

# ── Constants ──────────────────────────────────────────────────────────────
DRIVE_BASE = Path("/content/drive/MyDrive/StJoanAudit")
WORKSPACE_DIR = DRIVE_BASE / "workspace"
REPORTS_DIR = DRIVE_BASE / "reports"
CONFIG_DIR = DRIVE_BASE / "config"
INSTALL_FLAG = CONFIG_DIR / ".installed"
OPENCLAW_CONFIG = CONFIG_DIR / "openclaw.json"
VENV_DIR = DRIVE_BASE / "venv"
OMNIGENT_DIR = DRIVE_BASE / "omnigent"
REPO_DIR = DRIVE_BASE / "st-joan-of-arc"
OPENCLAW_HOME = DRIVE_BASE / ".openclaw"

# GitHub
GITHUB_ORG = "proyectosescallon-santi"
GITHUB_REPO = "stjoanofarc"
GITHUB_URL = f"https://github.com/{GITHUB_ORG}/{GITHUB_REPO}.git"

# OpenClaw npm package
OPENCLAW_NPM = "openclaw"

# ── Logging ────────────────────────────────────────────────────────────────
LOG = []

def log(msg: str):
    ts = datetime.now().strftime("%H:%M:%S")
    line = f"[{ts}] {msg}"
    print(line)
    LOG.append(line)

def log_title(title: str):
    sep = "=" * 60
    log("")
    log(sep)
    log(f"  {title}")
    log(sep)

def log_step(step: str, status: str = "..."):
    log(f"  › {step}: {status}")

# ── Helpers ────────────────────────────────────────────────────────────────

def run(cmd: str, cwd: str | None = None, check: bool = True, capture: bool = False) -> subprocess.CompletedProcess:
    """Run a shell command."""
    log_step(f"Running: {cmd[:120]}")
    try:
        result = subprocess.run(
            cmd,
            shell=True,
            cwd=cwd or str(WORKSPACE_DIR),
            capture_output=capture,
            text=True,
            timeout=600,
        )
        if check and result.returncode != 0:
            log(f"  ✗ FAILED (exit={result.returncode}): {result.stderr[:300] if result.stderr else '(no stderr)'}")
        return result
    except subprocess.TimeoutExpired:
        log("  ✗ TIMEOUT (600s)")
        raise

def pip_install(pkg: str):
    return run(f"pip install -q {pkg}")

def npm_install(pkg: str, global_flag: bool = False):
    flag = "-g" if global_flag else ""
    return run(f"npm install {flag} {pkg}")

# ── Phase 0: Ensure Persistence Ready ─────────────────────────────────────

def ensure_drive_mounted():
    """Mount Google Drive if not already."""
    log_title("Fase 0: Montar Google Drive")
    drive_path = Path("/content/drive")
    if drive_path.exists():
        log("  ✓ Drive ya montado")
        return

    try:
        from google.colab import drive
        drive.mount("/content/drive")
        log("  ✓ Drive montado exitosamente")
    except ImportError:
        log("  ⚠ No estamos en Colab. Usando directorio local ./StJoanAudit")
        os.makedirs("./StJoanAudit", exist_ok=True)

def ensure_dirs():
    """Create all persistent directories."""
    for d in [DRIVE_BASE, WORKSPACE_DIR, REPORTS_DIR, CONFIG_DIR]:
        d.mkdir(parents=True, exist_ok=True)
    log("  ✓ Directorios persistentes listos")

# ── Phase 1: Load Secrets ─────────────────────────────────────────────────

def load_secrets() -> dict:
    """Load API keys from Colab userdata or env vars."""
    log_title("Fase 1: Cargar Secrets")

    secrets = {
        "DEEPSEEK_KEY": None,
        "GITHUB_TOKEN": None,
    }

    # Try Colab userdata first
    try:
        from google.colab import userdata
        for key in secrets:
            try:
                secrets[key] = userdata.get(key)
            except Exception:
                pass
    except ImportError:
        pass

    # Fall back to env vars
    for key in secrets:
        if not secrets.get(key):
            secrets[key] = os.environ.get(key)

    if secrets["DEEPSEEK_KEY"]:
        log("  ✓ DEEPSEEK_KEY encontrada")
    else:
        log("  ⚠ DEEPSEEK_KEY no encontrada. Modo limitado.")

    if secrets["GITHUB_TOKEN"]:
        log("  ✓ GITHUB_TOKEN encontrado")
    else:
        log("  ⚠ GITHUB_TOKEN no encontrado. Usando URL pública.")

    return secrets

# ── Phase 2: Install Dependencies ────────────────────────────────────────

def get_github_url(secrets: dict) -> str:
    """Return authenticated or public GitHub URL."""
    if secrets.get("GITHUB_TOKEN"):
        return f"https://{secrets['GITHUB_TOKEN']}@github.com/{GITHUB_ORG}/{GITHUB_REPO}.git"
    return GITHUB_URL

def install_dependencies(secrets: dict):
    """Install OpenClaw and Omnigent if not already installed."""
    log_title("Fase 2: Instalar dependencias")

    already_installed = INSTALL_FLAG.exists()

    if already_installed:
        log("  ✓ Instalación previa detectada (flag presente)")
        # Still update pip/npm packages
        log_step("Actualizando pip packages...")
        pip_install("pyyaml requests")
        log("  ✓ Dependencias actualizadas")
        return

    log("  ── Instalando por primera vez ──")

    # System / Python
    log_step("Instalando dependencias Python...")
    pip_install("pyyaml requests")

    # Node.js check
    log_step("Verificando Node.js...")
    r = run("node --version", capture=True)
    if r.returncode == 0:
        log(f"  ✓ Node {r.stdout.strip()}")
    else:
        log("  ⚠ Node.js no disponible. Instalando nvm + node...")
        run("curl -fsSL https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash")
        os.environ["NVM_DIR"] = f"{os.environ.get('HOME', '/root')}/.nvm"
        run('source $NVM_DIR/nvm.sh && nvm install 20 --latest-npm')
        log("  ✓ Node.js instalado via nvm")

    # OpenClaw
    log_step("Instalando OpenClaw (global via npm)...")
    result = npm_install(OPENCLAW_NPM, global_flag=True)
    if result.returncode != 0:
        log("  ⚠ npm global falló, intentando local...")
        npm_install(OPENCLAW_NPM)

    # Omnigent
    log_step("Preparando Omnigent...")
    if not OMNIGENT_DIR.exists():
        run(f"git clone https://github.com/mckaywrigley/omnigent.git {OMNIGENT_DIR}", check=False)
        if OMNIGENT_DIR.exists():
            log("  ✓ Omnigent clonado")
        else:
            log("  ✗ No se pudo clonar Omnigent (continuando sin él)")

    # Create install flag
    INSTALL_FLAG.write_text(f"Installed: {datetime.now().isoformat()}")
    log("  ✓ Flag de instalación creado")

# ── Phase 3: Clone / Update Repo ─────────────────────────────────────────

def sync_repo(secrets: dict):
    """Clone or update the St. Joan of Arc repository."""
    log_title("Fase 3: Sincronizar repositorio")

    github_url = get_github_url(secrets)

    if REPO_DIR.exists():
        log_step("Repositorio existe — haciendo pull...")
        run(f"git -C {REPO_DIR} pull", check=False)
        log("  ✓ Repositorio actualizado")
    else:
        log_step("Clonando repositorio...")
        run(f"git clone {github_url} {REPO_DIR}")
        log("  ✓ Repositorio clonado")

    # Show status
    r = run(f"git -C {REPO_DIR} log --oneline -3", capture=True)
    if r.returncode == 0:
        log(f"  Últimos commits:\n{r.stdout.strip()}")

# ── Phase 4: Write openclaw.json ─────────────────────────────────────────

def write_openclaw_config(secrets: dict):
    """Write openclaw.json config to persistent location."""
    log_title("Fase 4: Configurar OpenClaw")

    api_key = secrets.get("DEEPSEEK_KEY", "${DEEPSEEK_API_KEY}")

    config = {
        "models": {
            "providers": {
                "deepseek": {
                    "baseUrl": "https://api.deepseek.com",
                    "apiKey": api_key,
                    "models": [
                        {
                            "id": "deepseek-reasoner",
                            "name": "DeepSeek Reasoner"
                        }
                    ]
                }
            }
        },
        "agents": {
            "defaults": {
                "model": {
                    "primary": "deepseek/deepseek-reasoner"
                }
            }
        },
        "workspace": {
            "path": str(WORKSPACE_DIR)
        }
    }

    OPENCLAW_CONFIG.write_text(json.dumps(config, indent=2))
    log(f"  ✓ Config escrita en {OPENCLAW_CONFIG}")

    # Symlink ~/.openclaw -> Drive persistent location
    openclaw_home = Path.home() / ".openclaw"
    if openclaw_home.exists() and not openclaw_home.is_symlink():
        log(f"  ⚠ ~/.openclaw ya existe como directorio, respaldando...")
        backup = Path.home() / ".openclaw.bak"
        if not backup.exists():
            shutil.move(str(openclaw_home), str(backup))
            log(f"  → Respaldado en {backup}")

    if not openclaw_home.exists():
        try:
            openclaw_home.symlink_to(str(OPENCLAW_HOME))
            log("  ✓ Symlink ~/.openclaw → Drive")
        except (OSError, AttributeError):
            log("  ⚠ No se pudo crear symlink. Copiando config en su lugar.")
            os.makedirs(str(openclaw_home), exist_ok=True)
            shutil.copy(str(OPENCLAW_CONFIG), str(openclaw_home / "openclaw.json"))
    else:
        log("  ✓ Symlink ya existe")

# ── Phase 5: Run Audit ───────────────────────────────────────────────────

def run_audit(secrets: dict):
    """Run the project audit and generate report."""
    log_title("Fase 5: Auditoría del proyecto")

    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    report_path = REPORTS_DIR / f"audit_{timestamp}.md"

    findings = []
    errors = []
    warnings = []

    def add_finding(severity: str, category: str, message: str, details: str = ""):
        findings.append({"severity": severity, "category": category, "message": message, "details": details})
        if severity == "error":
            errors.append(message)
        elif severity == "warning":
            warnings.append(message)

    # 5a: Check package.json
    log_step("Verificando package.json...")
    pkg_json = REPO_DIR / "package.json"
    if pkg_json.exists():
        pkg = json.loads(pkg_json.read_text())
        log(f"  Nombre: {pkg.get('name', 'N/A')}")
        log(f"  Versión: {pkg.get('version', 'N/A')}")
        add_finding("info", "package.json", "Package.json válido", json.dumps(pkg, indent=2))
    else:
        add_finding("error", "package.json", "package.json no encontrado")

    # 5b: Check Cargo.toml (Rust backend)
    log_step("Verificando Cargo.toml...")
    cargo_toml = REPO_DIR / "src-tauri" / "Cargo.toml"
    if cargo_toml.exists():
        add_finding("info", "Rust", "Cargo.toml encontrado")
        cargo_content = cargo_toml.read_text()
        if "tauri" in cargo_content.lower():
            add_finding("info", "Rust", "Tauri dependency presente")
        if "serde" in cargo_content.lower():
            add_finding("info", "Rust", "Serde dependency presente")
    else:
        add_finding("error", "Rust", "Cargo.toml no encontrado en src-tauri/")

    # 5c: Check frontend files
    log_step("Verificando frontend...")
    index_html = REPO_DIR / "src" / "index.html"
    app_js = REPO_DIR / "src" / "app.js"
    style_css = REPO_DIR / "src" / "style.css"

    if index_html.exists():
        html_content = index_html.read_text()
        add_finding("info", "Frontend", "index.html presente", f"Tamaño: {len(html_content)} bytes")
    else:
        add_finding("error", "Frontend", "index.html no encontrado en src/")

    if app_js.exists():
        js_content = app_js.read_text()
        # Basic security checks
        if "innerHTML" in js_content and "DOMPurify" not in js_content:
            add_finding("warning", "Security", "Uso de innerHTML sin DOMPurify — posible XSS")
        # Check for hardcoded secrets
        import re
        secret_patterns = [
            # API key assignment with a real-looking value (not empty string, label, or placeholder)
            (r'(?i)api[_-]?key\s*[=:]\s*["\'](?!\s*$)(?!.*\b(?:API Key|api_key|Clave|label|placeholder|i18n|t\(|getItem)\b)[A-Za-z0-9_\-]{8,}["\']', "Posible API key hardcodeada"),
            (r'(?i)sk-[a-zA-Z0-9]{20,}', "Posible OpenAI/DeepSeek key hardcodeada"),
            (r'(?i)ghp_[a-zA-Z0-9]{36}', "Posible GitHub token hardcodeado"),
        ]
        for pattern, desc in secret_patterns:
            if re.search(pattern, js_content):
                add_finding("error", "Security", f"{desc} en app.js")
        add_finding("info", "Frontend", f"app.js presente: {len(js_content)} bytes, {len(js_content.splitlines())} líneas")
    else:
        add_finding("error", "Frontend", "app.js no encontrado en src/")

    if style_css.exists():
        add_finding("info", "Frontend", "style.css presente")
    else:
        add_finding("warning", "Frontend", "style.css no encontrado")

    # 5d: Check Rust source files
    log_step("Verificando Rust source...")
    rust_src = REPO_DIR / "src-tauri" / "src"
    if rust_src.exists():
        rs_files = list(rust_src.rglob("*.rs"))
        add_finding("info", "Rust", f"{len(rs_files)} archivos .rs encontrados")
        for rs_file in rs_files:
            add_finding("info", "Rust", f"  {rs_file.relative_to(rust_src.parent)}")
    else:
        add_finding("error", "Rust", "Directorio src-tauri/src/ no encontrado")

    # 5e: Check for README
    log_step("Verificando README...")
    readme = REPO_DIR / "README.md"
    if readme.exists():
        add_finding("info", "Documentation", "README.md presente")
        readme_text = readme.read_text()
        if "installation" in readme_text.lower() or "install" in readme_text.lower():
            add_finding("info", "Documentation", "README contiene instrucciones de instalación")
    else:
        add_finding("error", "Documentation", "README.md no encontrado")

    # 5f: Check for .gitignore
    log_step("Verificando .gitignore...")
    gitignore = REPO_DIR / ".gitignore"
    if gitignore.exists():
        gi = gitignore.read_text()
        if "target" in gi:
            add_finding("info", "Config", ".gitignore cubre target/ (builds Rust)")
        if "node_modules" in gi:
            add_finding("info", "Config", ".gitignore cubre node_modules")
        if ".env" in gi:
            add_finding("info", "Config", ".gitignore cubre .env")
    else:
        add_finding("warning", "Config", ".gitignore no encontrado")

    # 5g: UI/UX review (static analysis of app.js)
    log_step("Evaluando UI/UX (análisis estático)...")
    if app_js.exists():
        js_content = app_js.read_text()
        # Check for i18n
        if "i18n" in js_content.lower() or "lang" in js_content.lower() or "translations" in js_content.lower():
            add_finding("info", "UI/UX", "Soporte de internacionalización (i18n) detectado")
        # Check for error handling
        if "catch" in js_content:
            add_finding("info", "UI/UX", "Manejo de errores (try/catch) presente")
        if "loading" in js_content.lower() or "spinner" in js_content.lower():
            add_finding("info", "UI/UX", "Estados de carga detectados")
        # Check for Tauri API calls
        if "@tauri-apps" in js_content or "invoke" in js_content:
            add_finding("info", "Architecture", "Llamadas Tauri API detectadas en frontend")

    # ── Generate Report ──
    log_step("Generando reporte...")
    now = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
    error_count = len(errors)
    warning_count = len(warnings)
    info_count = sum(1 for f in findings if f["severity"] == "info")

    report_lines = [
        f"# St. Joan of Arc — Auditoría Automatizada",
        f"",
        f"**Fecha:** {now}",
        f"**Repositorio:** {GITHUB_ORG}/{GITHUB_REPO}",
        f"**Rama:** main",
        f"",
        f"---",
        f"",
        f"## Resumen",
        f"",
        f"| Métrica | Valor |",
        f"|---------|-------|",
        f"| Errores | {error_count} |",
        f"| Advertencias | {warning_count} |",
        f"| Info | {info_count} |",
        f"| Total hallazgos | {len(findings)} |",
        f"",
        f"---",
        f"",
        f"## Hallazgos por Categoría",
        f"",
    ]

    # Group by category
    from collections import defaultdict
    by_category = defaultdict(list)
    for f in findings:
        by_category[f["category"]].append(f)

    for cat in sorted(by_category.keys()):
        items = by_category[cat]
        report_lines.append(f"### {cat} ({len(items)})")
        report_lines.append("")
        for item in items:
            icon = {"error": "🔴", "warning": "🟡", "info": "🔵"}.get(item["severity"], "⚪")
            report_lines.append(f"- {icon} **[{item['severity'].upper()}]** {item['message']}")
            if item["details"]:
                report_lines.append(f"  ```")
                report_lines.append(f"  {item['details'][:300]}")
                report_lines.append(f"  ```")
        report_lines.append("")

    report_lines.extend([
        "---",
        "",
        "## Recomendaciones",
        "",
    ])

    if errors:
        report_lines.append("### Prioritario")
        report_lines.append("")
        for e in errors:
            report_lines.append(f"- ❌ {e}")
        report_lines.append("")

    if warnings:
        report_lines.append("### Sugerencias")
        report_lines.append("")
        for w in warnings:
            report_lines.append(f"- ⚠️ {w}")
        report_lines.append("")

    report_lines.extend([
        "---",
        "",
        "*Reporte generado automáticamente por setup_colab.py*",
        f"*Timestamp: {now}*",
        "",
    ])

    report = "\n".join(report_lines)
    report_path.write_text(report, encoding="utf-8")
    log(f"  ✓ Reporte guardado en {report_path}")

    # Print summary to console
    log("")
    log("═══ RESUMEN DE AUDITORÍA ═══")
    log(f"  Errores:     {error_count}")
    log(f"  Advertencias: {warning_count}")
    log(f"  Info:         {info_count}")
    log(f"  Reporte:      {report_path}")

    return report_path

# ── Phase 6: Verify OpenClaw Works ───────────────────────────────────────

def verify_openclaw(api_key=None):
    """Verify OpenClaw is installed and can run."""
    log_title("Fase 6: Verificar OpenClaw")

    r = run("openclaw --version", check=False, capture=True)
    if r.returncode == 0:
        log(f"  ✓ OpenClaw: {r.stdout.strip()}")
    else:
        log("  ⚠ OpenClaw no responde al comando 'openclaw'")

    # Write a .env file with the DeepSeek key if available
    if api_key:
        env_file = WORKSPACE_DIR / ".env"
        env_file.write_text(f"DEEPSEEK_API_KEY={secrets['DEEPSEEK_KEY']}\n")
        log("  ✓ .env escrito en workspace")

# ── Main Orchestration ───────────────────────────────────────────────────

def main():
    log_title("St. Joan of Arc — Colab Automation")
    log(f"Inicio: {datetime.now().isoformat()}")
    log("")

    secrets = {}
    try:
        ensure_drive_mounted()
        ensure_dirs()
        secrets = load_secrets()
    except Exception as e:
        log(f"  ✗ Error en setup inicial: {e}")
        raise

    try:
        install_dependencies(secrets)
    except Exception as e:
        log(f"  ✗ Error instalando dependencias: {e}")

    try:
        sync_repo(secrets)
    except Exception as e:
        log(f"  ✗ Error sincronizando repo: {e}")

    try:
        write_openclaw_config(secrets)
    except Exception as e:
        log(f"  ✗ Error configurando OpenClaw: {e}")

    try:
        report_path = run_audit(secrets)
    except Exception as e:
        log(f"  ✗ Error en auditoría: {e}")
        report_path = None

    try:
        verify_openclaw(secrets.get("DEEPSEEK_KEY"))
    except Exception as e:
        log(f"  ✗ Error verificando OpenClaw: {e}")

    # ── Final Summary ──
    log("")
    log_title("COMPLETADO")
    log(f"Drive base:     {DRIVE_BASE}")
    log(f"Workspace:      {WORKSPACE_DIR}")
    log(f"Reportes:       {REPORTS_DIR}")
    log(f"Config:         {CONFIG_DIR}")
    log(f"Repositorio:    {REPO_DIR}")
    if report_path:
        size = report_path.stat().st_size
        log(f"Último reporte: {report_path} ({size} bytes)")
    log("")
    log("Para ejecutar diariamente:")
    log("  !python daily_run.py")
    log("")

    # Copy daily_run.py to scripts/ (if not already there)
    scripts_dir = DRIVE_BASE / "scripts"
    scripts_dir.mkdir(parents=True, exist_ok=True)
    daily_src = REPO_DIR / "scripts" / "colab" / "daily_run.py"
    daily_dst = scripts_dir / "daily_run.py"
    if not daily_dst.exists() and daily_src.exists():
        import shutil
        shutil.copy(str(daily_src), str(daily_dst))
        log("  ✓ daily_run.py copiado a scripts/")
    elif not daily_dst.exists():
        log("  ⚠ daily_run.py no encontrado en repo (se creará manualmente)")

    # Save execution log
    log_path = REPORTS_DIR / f"run_{datetime.now().strftime('%Y%m%d_%H%M%S')}.log"
    log_path.write_text("\n".join(LOG))
    log(f"Log guardado: {log_path}")

if __name__ == "__main__":
    main()
