# Revisión 7.1.1 — Administración de playlists locales

## Objetivo
Permitir administrar el contenido de una playlist desde la sección Listas, sin tener que cargarla previamente en la cola.

## Cambios incluidos
- Panel independiente para playlists, pistas y acciones; `Tab` recorre los tres paneles.
- Navegación de las pistas con `↑` / `↓`.
- `Enter` sobre una pista reemplaza la cola por esa única pista y la reproduce.
- `x` sobre una pista la quita de la playlist; el archivo original no se elimina. En Favoritas, quita solamente la marca.
- `Alt+↑` / `Alt+↓` mueve la pista seleccionada y guarda el orden en SQLite.
- Las acciones existentes para agregar/quitar canciones o carpetas siguen disponibles en el panel Acciones.
- `Enter` sobre el panel de playlists conserva la reproducción de la playlist completa.

## Pruebas pendientes en el equipo de desarrollo
- `cargo fmt --check`
- `cargo test`
- `cargo clippy --all-targets --all-features -- -D warnings`
- Prueba manual de reproducción individual, eliminación no destructiva, agregado y reordenamiento persistente.
- Verificar que la reproducción continúa al cambiar a Podcasts y otras vistas.

## Limitación de esta entrega
El entorno donde se preparó este paquete no dispone de `cargo` ni `rustfmt`; por tanto, no se declara compilación ni pruebas Rust superadas. La validación final debe realizarse en el entorno Omarchy del usuario.
