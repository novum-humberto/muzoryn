# 📻 Radio

Pulsa `7`. `Tab` (adelante) y `←`/`→` (atrás y adelante) recorren las secciones: **Todas → Favoritas ★ → Recientes → Playlists → Explorar Radio Browser**.

![Radio Browser](capturas/novedades-7.0/radio-browser.png)

## Playlists de radio, en una frase
Desde la 7.0 las emisoras se organizan en **colecciones independientes**: **Todas** (tus emisoras guardadas), **Favoritas ★**, **Recientes** y **Playlists** (listas que tú creas o importas desde un archivo). Importar un M3U/M3U8, PLS, XSPF o JSON crea una playlist **aparte**, con el nombre del archivo, y ya no mezcla sus emisoras con «Todas».

## Añadir emisoras
- **Por URL:** `a` (o `Ctrl+A`) → pega la dirección del stream → Enter → escribe un nombre o déjalo vacío (se usa el que anuncia el stream, o el dominio). `x` dos veces la quita.
- **Desde Radio Browser:** `Tab` hasta *Explorar Radio Browser* → `/` → escribe la búsqueda → `Enter` reproduce y guarda la emisora en **Todas** (si ya estaba guardada no se duplica). Pulsa `l` para añadir el resultado a una playlist existente o escribe un nombre nuevo para crearla.
- **Editando `settings.toml`:** los bloques `[[stations]]` siguen funcionando; al entrar en Radio se incorporan los nuevos.
- **Importando un archivo:** `i` crea una playlist independiente con el nombre del archivo. No mezcla sus emisoras en **Todas**.
- **Crear una playlist vacía:** `Ctrl+N` y escribe el nombre.
- **Abrir una playlist:** `Tab` hasta **Playlists**, selecciona la lista y pulsa `Enter`. Dentro, `Enter` reproduce la emisora seleccionada; `Esc` vuelve al índice de playlists.
- **Quitar contenido:** dentro de una playlist, `x` dos veces quita la emisora de esa lista. En el índice de playlists, `x` dos veces elimina la lista completa. Ninguna de estas operaciones borra emisoras de otras listas.
- **Añadir desde Todas:** selecciona una emisora y pulsa `l`; escribe el nombre de una playlist existente o uno nuevo.
- **Exportar:** dentro de una playlist, `Ctrl+E` exporta esa lista.

## Mouse
Las pestañas (*Todas · Favoritas ★ · Recientes · Playlists · Explorar Radio Browser*) se eligen con un clic; un clic selecciona una emisora o playlist y el doble clic la reproduce o abre. El **clic derecho** abre el menú de acciones: Reproducir · Favorito · Quitar/eliminar · Añadir emisora/podcast (URL) · Cambiar panel/pestaña · Actualizar.

![Menú contextual de Radio](capturas/novedades-7.1/mouse-menu-radio.png)

Más en [Mouse y arrastrar y soltar](mouse.md).

## Radio Browser
Busca por nombre o con filtros, en español o en inglés:

```text
género:salsa país:cuba idioma:español
genre:salsa country:cuba language:Spanish
```

MUZORYN traduce idiomas (español, inglés, francés…) y los géneros más comunes (clásica, noticias, deportes, reguetón…) al nombre que usa Radio Browser. Lo que no reconoce se envía tal cual. La búsqueda requiere Internet; tu lista local funciona sin conexión.

## Favoritas y recientes
- `f` marca o desmarca la emisora seleccionada (también un resultado de Radio Browser, que además se añade a *Todas*). Desde otra vista, `f` marca la emisora que está sonando. Se guarda como `fav = true`.
- **Recientes:** las últimas 10 emisoras (`recent_stations`). En esa sección `x` solo la quita del historial.

## Mientras suena
- **Canción en vivo:** si la emisora envía metadatos ICY se muestra *artista – canción* y, debajo, el nombre de la emisora. Si no, la emisora y su género.
- **Estados:** *Conectando…*, *En vivo*, *Reconectando…*, *Emisora no disponible*.
- **Reconexión:** si el flujo se corta, reintenta solo con esperas de 0, 2, 5, 10, 20 y 30 s; si todos fallan, se detiene y avisa.
- **Conexión lenta:** abrir una emisora no bloquea la interfaz; si falla, sigue sonando lo anterior. `s` cancela. El audio se lee con ~1 MiB de antelación.
- Las emisoras en directo no admiten buscar dentro de la pista.

## Importar y exportar emisoras (7.0)

![Importar lista de emisoras](capturas/novedades-7.0/radio-importar-lista.png)

| Tecla | Acción |
|:-:|---|
| `i` | Abre un navegador de archivos filtrado a `.m3u`, `.m3u8`, `.pls`, `.xspf` y `.json`. `↑`/`↓` mueven, `Enter` abre carpeta o importa, `Backspace` sube, `Esc` cancela |
| `Ctrl+E` | Exporta la colección actual o la playlist abierta |

- **Importar** crea una lista separada y omite URLs duplicadas dentro del mismo archivo. Solo se aceptan `http://` y `https://`, y se conserva el orden.
- **Exportar** crea los formatos compatibles (M3U, M3U8, PLS, XSPF y JSON) en `~/.local/share/muzoryn/exports/radio/` (o el equivalente según `XDG_DATA_HOME` / `MUZORYN_DATA_DIR`). En **Todas** exporta las emisoras guardadas; dentro de una playlist exporta solo esa playlist; en *Radio Browser*, exporta todos los resultados de la búsqueda actual.
- La importación desde una URL remota no está disponible: se importan archivos locales.

## Privacidad
Al reproducir una emisora que vino de Radio Browser se envía a su API **solo el identificador** (`stationuuid`) para contar su popularidad. Se desactiva con `radio_click_count = false`. Las emisoras añadidas por URL no envían nada. Ver [Seguridad y privacidad](seguridad.md).

## Teclas multimedia
Ver [Daemon y control externo](daemon-y-control.md).
