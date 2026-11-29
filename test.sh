#!/usr/bin/env bash
# Verificación integral de desarrollo de MUZORYN.
# Ejecuta las comprobaciones automatizadas desde un único punto de entrada.
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

run() {
  printf '\n\033[1;36m==> %s\033[0m\n' "$1"
  shift
  "$@"
}

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: instala Rust y Cargo antes de ejecutar las pruebas." >&2
  exit 127
fi

echo "MUZORYN — verificación integral"
echo "Directorio: $ROOT"
echo "Rust: $(rustc --version)"
echo "Cargo: $(cargo --version)"

run "Formato Rust" cargo fmt --all -- --check
run "Pruebas automatizadas (todos los objetivos y características)" cargo test --all-targets --all-features
run "Análisis Clippy (todos los objetivos y características)" cargo clippy --all-targets --all-features -- -D warnings

printf '\n\033[1;32mTodas las comprobaciones automatizadas finalizaron correctamente.\033[0m\n'
