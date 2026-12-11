#!/usr/bin/env bash
# Detiene la aplicación y el túnel de demostración.
set -euo pipefail

pkill -x nakama-store 2>/dev/null || true
pkill -f 'ssh.*serveo\.net' 2>/dev/null || true
pkill -f 'ssh.*a\.pinggy\.io' 2>/dev/null || true
echo "Procesos de demostración detenidos."
