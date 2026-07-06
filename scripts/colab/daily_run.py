#!/usr/bin/env python3
"""
daily_run.py — St. Joan of Arc Daily Colab Audit Runner
========================================================
Thin wrapper that sources the persistent setup and runs the audit.

Usage:
    !python daily_run.py

This script:
  1. Syncs the latest setup_colab.py from Gist (or uses local copy)
  2. Runs setup_colab.py in 'audit-only' mode if already installed
  3. Saves results to Drive
"""

import os
import sys
import subprocess
from pathlib import Path
from datetime import datetime

# ── Config ────────────────────────────────────────────────────────────────
GIST_URL = "https://gist.githubusercontent.com/proyectosescallon-sati/GIST_ID/raw/setup_colab.py"
# ^ Replace GIST_ID after uploading to GitHub Gist

DRIVE_BASE = Path("/content/drive/MyDrive/StJoanAudit")
SCRIPTS_DIR = DRIVE_BASE / "scripts"
LOCAL_SETUP = SCRIPTS_DIR / "setup_colab.py"

# ── Logging ────────────────────────────────────────────────────────────────
def log(msg: str):
    ts = datetime.now().strftime("%H:%M:%S")
    print(f"[{ts}] {msg}")

# ── Steps ──────────────────────────────────────────────────────────────────

def ensure_dirs():
    SCRIPTS_DIR.mkdir(parents=True, exist_ok=True)

def sync_setup_script():
    """Try to download latest setup_colab.py from Gist, fall back to local."""
    log("Descargando última versión de setup_colab.py desde Gist...")
    result = subprocess.run(
        f"wget -q -O {LOCAL_SETUP} {GIST_URL}",
        shell=True,
        capture_output=True,
        text=True,
    )
    if result.returncode == 0 and LOCAL_SETUP.exists():
        log("  ✓ Gist descargado")
        return True
    else:
        log("  ⚠ No se pudo descargar desde Gist. Buscando copia local...")
        # Check in the st-joan-of-arc repo
        repo_copy = DRIVE_BASE / "st-joan-of-arc" / "scripts" / "colab" / "setup_colab.py"
        if repo_copy.exists():
            log("  ✓ Usando copia desde el repositorio local")
            import shutil
            shutil.copy(str(repo_copy), str(LOCAL_SETUP))
            return True
        log("  ✗ No hay copia de setup_colab.py disponible")
        return False

def run_setup():
    """Execute setup_colab.py."""
    if not LOCAL_SETUP.exists():
        log("  ✗ setup_colab.py no encontrado. Abortando.")
        return False

    log("Ejecutando setup_colab.py...")
    log("")

    result = subprocess.run(
        ["python", str(LOCAL_SETUP)],
        cwd=str(DRIVE_BASE),
    )

    log("")
    if result.returncode == 0:
        log("✅ daily_run.py completado exitosamente")
        return True
    else:
        log(f"❌ daily_run.py falló con código {result.returncode}")
        return False

# ── Main ──────────────────────────────────────────────────────────────────

def main():
    print("=" * 60)
    print("  St. Joan of Arc — Daily Audit Runner")
    print(f"  {datetime.now().strftime('%Y-%m-%d %H:%M:%S')}")
    print("=" * 60)
    print()

    # Ensure Google Drive mounted
    drive_path = Path("/content/drive")
    if not drive_path.exists():
        log("Montando Google Drive...")
        try:
            from google.colab import drive
            drive.mount("/content/drive")
        except ImportError:
            log("  ⚠ No estamos en Colab; usando directorio local")
            DRIVE_BASE.mkdir(parents=True, exist_ok=True)

    ensure_dirs()

    if sync_setup_script():
        run_setup()

    log("")
    log("Listo. Revisa los reportes en:")
    log(f"  {DRIVE_BASE / 'reports'}/")
    log("")
    log("💡 Para automatizar:")
    log("   1. Sube setup_colab.py a un Gist público")
    log("   2. Reemplaza GIST_ID en daily_run.py")
    log("   3. En Colab: !python daily_run.py")

if __name__ == "__main__":
    main()
