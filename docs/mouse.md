# 🖱️ Mouse y arrastrar y soltar

MUZORYN se sigue manejando **100 % con el teclado**, pero desde la 7.1 también puedes usar el mouse en todas las vistas. Ambos métodos conviven: puedes cambiar de uno a otro en cualquier momento. El mouse no cambia el motor de audio, el daemon ni los atajos.

> **Requisito:** una terminal con reporte de mouse (la mayoría de las modernas: foot, Kitty, Alacritty, WezTerm, Ghostty…; las capturas de esta documentación son de **foot**). Con la ventana por debajo de **70 × 20** celdas la interfaz no se dibuja y los clics se ignoran.

## Resumen rápido

| Gesto | Qué hace |
|---|---|
| **Clic izquierdo** en el menú lateral | Cambia de vista (Inicio, Biblioteca, Búsqueda…) |
| **Clic izquierdo** en una fila | Selecciona ese elemento (canción, carpeta, emisora, episodio, lista, pestaña…) |
| **Doble clic** (≤ 400 ms, mismo punto) | Activa el elemento: reproduce o abre (equivale a `Enter`) |
| **Clic derecho** | Selecciona lo señalado y abre el **menú contextual de acciones** |
| **Rueda** | Mueve la selección arriba/abajo |
| **Rueda sobre el reproductor** | Sube o baja el volumen |
| **Clic en la barra de progreso** | Salta a ese punto de la canción |
| **Clic en la barra de volumen** | Fija el volumen |
| **Clic en los botones del reproductor** | Anterior · pausa/reanudar · siguiente · aleatorio · repetir |

## Selección directa en cada vista

El clic selecciona directamente el elemento bajo el puntero, sin tener que moverte con las flechas, en:

- **Inicio:** pistas de la cola.
- **Biblioteca:** árbol de carpetas y tabla de canciones (el clic también cambia el foco entre ambos paneles).
- **Búsqueda:** canciones, álbumes y artistas (los encabezados de grupo no se pueden seleccionar).
- **Cola:** pistas de la cola.
- **Álbumes y artistas:** tarjetas de la cuadrícula y sus pestañas (Álbumes / Artistas / Géneros).
- **Listas:** playlists, pistas de la playlist y panel de acciones.
- **Radio:** las pestañas (*Todas · Favoritas ★ · Recientes · Playlists · Explorar Radio Browser*), las emisoras, las playlists y los resultados de Radio Browser.
- **Podcasts:** canales, episodios, secciones del directorio (Populares / Categorías), categorías y resultados.
- **Audio y EQ:** un clic sobre una banda la selecciona.
- **Ajustes:** el panel lateral permite elegir la sección.

## Menú contextual (clic derecho)

Un clic derecho **selecciona lo que está bajo el puntero** y abre un menú «Acciones» con todo lo que puedes hacer en esa vista. Es la forma más cómoda de descubrir las funciones sin memorizar atajos.

<div align="center">
<img src="capturas/novedades-7.1/mouse-menu-carpeta.png" alt="Menú contextual sobre una carpeta de la Biblioteca, con la acción «Quitar carpeta de la biblioteca (no del disco)»" width="100%">
<br><sub>Biblioteca · clic derecho sobre una carpeta: incluye <i>Quitar carpeta de la biblioteca (no del disco)</i></sub>
</div>

- **Clic** en una fila la ejecuta. **Rueda** desplaza el menú si es largo. **Clic fuera** o **clic derecho** lo cierra. También funciona con el teclado (`↑`/`↓`, `Enter`, `Esc`).
- Cada vista ofrece sus acciones propias, y **todas** terminan con las mismas acciones comunes: *Detener · Buscar · Ventana de descargas · Ayuda · Manual completo · Cerrar la interfaz (el daemon sigue sonando) · Salir y detener el daemon*.

| Vista | Acciones propias del menú |
|---|---|
| **Biblioteca** | Reproducir/abrir · Añadir a la cola · Favorito · Marcar/desmarcar · Quitar todas las marcas · Añadir (marcadas o actual) a la lista elegida · Cambiar panel/pestaña · Actualizar biblioteca · Añadir o quitar carpetas de música · **Quitar carpeta de la biblioteca** (solo con una carpeta seleccionada) |
| **Búsqueda** | Reproducir · Añadir a la cola · Favorito · Marcar · Quitar marcas · Añadir a la lista |
| **Cola** | Reproducir · Quitar/eliminar · Subir en la cola · Bajar en la cola · Vaciar la cola |
| **Álbumes y artistas** | Reproducir · Añadir a la cola · Favorito · Marcar · Quitar marcas · Añadir a la lista · Cambiar pestaña |
| **Listas** | Reproducir · Añadir a la cola · Nueva lista · Renombrar lista · Quitar/eliminar · Subir/Bajar en la cola · Importar lista · Exportar lista |
| **Radio** | Reproducir · Favorito · Quitar/eliminar · Añadir emisora/podcast (URL) · Cambiar panel/pestaña · Actualizar |
| **Podcasts** | Reproducir · Añadir a la cola · Descargar episodio · Descargar canal completo · Marcar/desmarcar · Quitar marcas · Añadir emisora/podcast (URL) · Explorar directorio · Cambiar panel · Actualizar feed · Quitar/eliminar |
| **Letras** | Adelantar / atrasar la letra |
| **Audio y EQ** | Ecualizador on/off · Preset · Crossfade · ReplayGain · Visualizador · Retroceder/avanzar |
| **Ajustes** | Siguiente tema · Recargar tema · Visualizador · ReplayGain · Crossfade |
| **Inicio / Completa** | Cambiar estilo del visualizador · Siguiente tema de color |

<details>
<summary><b>📸 Ver el menú contextual en cada vista</b></summary>
<br>

**Biblioteca (sobre una canción)**

<img src="capturas/novedades-7.1/mouse-menu-biblioteca.png" alt="Menú contextual sobre una canción de la Biblioteca" width="100%">

**Cola**

<img src="capturas/novedades-7.1/mouse-menu-cola.png" alt="Menú contextual de la Cola" width="100%">

**Álbumes y artistas**

<img src="capturas/novedades-7.1/mouse-menu-albumes.png" alt="Menú contextual de Álbumes" width="100%">

**Listas**

<img src="capturas/novedades-7.1/mouse-menu-listas.png" alt="Menú contextual de Listas" width="100%">

**Radio**

<img src="capturas/novedades-7.1/mouse-menu-radio.png" alt="Menú contextual de Radio" width="100%">

**Podcasts (episodios)**

<img src="capturas/novedades-7.1/mouse-menu-podcasts.png" alt="Menú contextual de Podcasts con el panel de detalles" width="100%">

**Podcasts (directorio por categorías)**

<img src="capturas/novedades-7.1/podcasts-directorio-menu.png" alt="Menú contextual en el directorio de podcasts" width="100%">

</details>

## Diálogos y ventanas flotantes

| Ventana | Clic izquierdo | Clic derecho | Rueda |
|---|---|---|---|
| **Selector de carpetas** (`Alt+M`, listas, importar) y **cuadros de texto** | Equivale a `Enter` | Equivale a `Esc` | `↑` / `↓` |
| **Confirmar «Quitar carpeta»** | Botones **[ Quitar ]** / **[ Cancelar ]** | Cancela | Desplaza |
| **Elegir descarga** (en paralelo / en cola) | Confirma la opción | Cancela | Cambia de opción |
| **Gestor de descargas** | — | Cierra | Desplaza |
| **Ayuda de atajos** | Cierra | Cierra | Desplaza |
| **Manual integrado** | Cierra | Cierra | Desplaza |

## Arrastrar y soltar archivos y carpetas

Puedes **arrastrar música desde tu gestor de archivos a la ventana de la terminal**. No es un «soltar» real: la terminal pega las rutas como texto (*bracketed paste*) y MUZORYN las interpreta. Acepta rutas escapadas, entre comillas, `file://…` (con `%20`), nombres con espacios, varias a la vez y mezcla de archivos y carpetas (por ejemplo, álbumes completos o canciones de varios álbumes). Solo se usan las rutas que existen.

<div align="center">
<img src="capturas/novedades-7.1/arrastrar-cancion.png" alt="Arrastrando una canción desde el gestor de archivos a la vista Listas de MUZORYN" width="100%">
<br><sub>Arrastrando una canción desde el gestor de archivos hacia MUZORYN (vista Listas)</sub>
</div>

**Qué ocurre según la vista en la que sueltes:**

| Vista | Resultado |
|---|---|
| **Biblioteca · Búsqueda · Álbumes** | Las **carpetas** se añaden como carpetas de música (`music_dirs`) y se re-escanean; las **canciones sueltas** se indexan. Si la carpeta ya estaba, avisa; si la habías quitado con `x`, la vuelve a incluir |
| **Cola · Inicio** | Las pistas se añaden a la cola (hasta 300 por soltada) |
| **Listas** | Las pistas se añaden a la **playlist elegida** (no a «Favoritas»: elige antes una lista propia) |
| **Otras vistas** | Avisa: «Suelta la música en Biblioteca, Cola o Listas» |

Notas:

- Si hay un cuadro de texto abierto, lo pegado se escribe en él (para pegar URLs o rutas manualmente).
- No se procesa mientras hay un selector de carpetas, un menú, la ayuda o el gestor de descargas abiertos.
- Los archivos nunca se mueven ni se borran del disco.
- Funciona si tu terminal y tu gestor de archivos soportan soltar rutas como texto (probado con foot; el resultado depende de la terminal). Si no, copia la ruta y pégala con `Ctrl`+`Shift`+`V`.

## Preguntas frecuentes

**¿Cómo selecciono texto con el mouse para copiarlo?** MUZORYN captura el mouse. En la mayoría de terminales, mantener `Shift` mientras arrastras salta la captura y permite seleccionar texto como siempre.

**¿Puedo desactivar el mouse?** No hay un ajuste para ello: los eventos de movimiento se ignoran y no consumen recursos. Todo lo que se hace con el mouse tiene su atajo de teclado equivalente ([Atajos](atajos.md)).

**El clic no hace nada.** Revisa que la terminal mida al menos 70 × 20 celdas y que tenga el reporte de mouse activado (tmux necesita `set -g mouse on`).
