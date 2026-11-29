# 📚 Biblioteca y listas

## La biblioteca
MUZORYN indexa las carpetas de `music_dirs` (en `settings.toml`) en una base SQLite (`~/.local/share/muzoryn/library.db`). El escaneo es incremental (por fecha de modificación) y lee etiquetas: título, artista, álbum, género, número de pista, duración y ReplayGain.

Formatos: mp3, flac, ogg/opus, wav, m4a/aac, aiff.

Pulsa `u` para actualizar tras añadir música.

## Gestionar las carpetas de música (`Alt+M`)
En el **primer inicio** se abre este navegador para que elijas tu música; después se abre en cualquier momento con `Alt+M` desde la interfaz.

| Tecla | Acción |
|---|---|
| `↑`/`↓` | Mover |
| `Enter` | Entrar en la carpeta |
| `Backspace` | Subir al directorio padre |
| `s` | **Añadir** la carpeta actual a la biblioteca |
| `x` | **Quitar** de la biblioteca la carpeta resaltada, sea una raíz o una subcarpeta (las subcarpetas se guardan en `excluded_dirs`) |
| `Esc` | Cerrar |

- Puedes recorrer todo el sistema de archivos, incluidos `/media`, `/mnt` y `/run/media`, para localizar memorias USB y discos externos.
- **Quitar una carpeta no borra nada del disco:** MUZORYN solo elimina del índice esas pistas, sus favoritos y sus referencias en listas. Una carpeta con nombre parecido no se ve afectada.
- Las rutas se guardan en `music_dirs`; también puedes editarlas a mano. `s` sobre una carpeta quitada (o soltarla de nuevo desde el gestor de archivos) la vuelve a incluir.

### Quitar una carpeta desde la vista Biblioteca
En el panel de carpetas de **Biblioteca (2)**:

- **Teclado:** `X` (mayúscula) sobre una carpeta abre un cartel de confirmación; `Enter` o `X` la quitan y `Esc` cancela.
- **Mouse:** clic derecho sobre la carpeta → *Quitar carpeta de la biblioteca (no del disco)*, y después clic en **[ Quitar ]** o **[ Cancelar ]**.

Los archivos **no se borran del disco**.

### Qué pasa al actualizar (`u`)
Se retiran de la biblioteca las pistas de carpetas que ya no existen o quedaron vacías, también si estaban en listas. Solo se **protegen** las raíces de discos externos desconectados (`/run/media`, `/media`, `/mnt`), para que tus listas no pierdan canciones solo por desenchufar un USB.

## Navegar y buscar
> 🖱️ Todas las vistas aceptan mouse (clic, doble clic, rueda y clic derecho) y arrastrar y soltar música desde el gestor de archivos: ver [Mouse](mouse.md).

- **Biblioteca (2):** árbol de carpetas a cualquier profundidad con contador de pistas.
- **Búsqueda (3):** canciones, álbumes y artistas a la vez.
- **Álbumes (5):** cuadrícula con portadas; pestañas Álbumes / Artistas / Géneros.

## Listas (6) · playlists locales

La vista **Listas** administra tus playlists **sin cargarlas antes en la cola**. Se divide en **tres zonas** y `Tab` recorre el foco entre ellas.

<div align="center">
<img src="capturas/novedades-7.1/listas-tres-paneles.png" alt="Vista Listas con tres paneles: Playlists, pistas de la playlist y Acciones" width="100%">
<br><sub>Listas · <b>Playlists</b> (izquierda) · <b>pistas</b> de la lista elegida (centro) · <b>Acciones</b> (derecha)</sub>
</div>

| Zona | Qué muestra | Teclas |
|---|---|---|
| **1 · Playlists** | «Favoritas» y tus listas, con su número de pistas | `↑`/`↓` eligen · `Enter` reproduce la lista completa · `Ctrl+N` nueva · `F2` renombra · `x` elimina · `i` importa · `Ctrl+E` exporta |
| **2 · Pistas** | El contenido de la lista elegida, que se actualiza al moverte por las playlists | `↑`/`↓` navegan · `Enter` **reproduce solo esa pista** · `x` la quita de la lista · `Alt+↑`/`Alt+↓` la mueven y **guardan el orden** |
| **3 · Acciones** | Crear lista · Editar nombre · Eliminar · Importar lista · Exportar lista · Añadir carpeta/canción · Quitar carpeta/canción | `↑`/`↓` eligen · `Enter` ejecuta |

Cosas que conviene saber:

- **Navegación independiente:** puedes recorrer y reproducir pistas de una playlist sin tocar la cola ni cargar la lista entera. `Enter` sobre una pista **reemplaza la cola por esa única pista** y la reproduce; `Enter` en la zona de playlists reproduce la lista completa.
- **Quitar no borra archivos:** `x` sobre una pista solo la saca de la playlist. En **Favoritas** quita únicamente la marca de favorito.
- **Reordenar:** `Alt+↑` / `Alt+↓` mueven la pista seleccionada y el orden queda guardado en la base de datos (SQLite) entre sesiones. **Favoritas** no tiene un orden editable y avisa si lo intentas.
- **Mouse:** clic para elegir playlist, pista o acción; doble clic para reproducir; clic derecho abre el menú contextual (Reproducir, Añadir a la cola, Nueva/Renombrar lista, Quitar, Subir/Bajar, Importar/Exportar). Ver [Mouse](mouse.md).
- **Arrastrar y soltar:** suelta canciones o carpetas desde tu gestor de archivos para añadirlas a la playlist elegida. Ver [Mouse y arrastrar y soltar](mouse.md#arrastrar-y-soltar-archivos-y-carpetas).


### Selección múltiple
1. En **Listas (6)** elige la lista destino.
2. Marca con `m` (otra vez para desmarcar): en Biblioteca una pista o carpeta entera, en Álbumes un álbum/artista/género, en Búsqueda pistas, álbumes o artistas, y en Cola la pista seleccionada.
3. Las marcadas muestran `+` y el encabezado indica cuántas llevas; se conservan al cambiar de vista.
4. `l` las añade todas a la lista. `M` quita las marcas. Sin marcas, `l` añade solo lo seleccionado.

### Añadir o quitar carpetas y canciones
En el panel *Acciones* de Listas hay dos entradas simétricas, que actúan sobre la lista seleccionada (o «Favoritas»):

| Acción | Tecla en el explorador | Efecto |
|---|---|---|
| **Añadir carpeta/canción** | `s` | Añade a la lista todas las canciones de la biblioteca que estén dentro de la carpeta resaltada (o de la actual), o la canción resaltada |
| **Quitar carpeta/canción** | `x` | Quita de la lista esas mismas canciones |

`Enter` entra en una carpeta, o aplica la acción a la canción resaltada; `Backspace` sube y `Esc` cierra. El explorador no se cierra tras cada acción, así que puedes encadenar varias. Solo cuentan las canciones ya indexadas en la biblioteca; las repetidas se omiten y los archivos no se borran del disco.

### Importar y exportar listas
En Listas, `i` abre un navegador de archivos (el formato se detecta por la extensión) y `Ctrl+E` exporta con el mismo flujo que Radio: primero pide el **nombre del archivo** (ya rellenado con el de la lista) y después la **extensión** (`m3u`, `m3u8`, `pls`, `toml`, `xspf` o `html`; vacío = todos). Si la lista está vacía avisa y no escribe nada; si el archivo ya existe no lo sobrescribe (añade `-2`, `-3`…). También está en *Acciones* → *Exportar lista*.

| Formato | Notas |
|---|---|
| **M3U / M3U8** | Decodifica rutas URL-encoded y `file://`; ignora streams HTTP; conserva entradas aunque el archivo no esté disponible; mantiene los metadatos `#EXTINF` en las entradas nuevas |
| **PLS** | Guarda el nombre de la lista en `PlaylistName` y lo recupera al importar |
| **TOML** | Importación tolerante |
| **XSPF** | XML estándar (VLC, Clementine…) |
| **HTML** | Se abre en el navegador y también se reimporta |

Destino de la exportación: `~/.local/share/muzoryn/exports/`. Los archivos con saltos de línea escapados literalmente (`\n`) y con BOM UTF-8 se leen correctamente.

Las **emisoras** tienen su propio importador/exportador: ver [Radio](radio.md).

## Letras
Coloca `cancion.lrc` junto a `cancion.flac`. En la vista Letras (9), `[` y `]` ajustan el desfase.
