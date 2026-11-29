use crossterm::{
    event::{
        self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
    },
    event::{DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture},
    execute,
};
use muzoryn::{
    app::App,
    config::{self, Settings},
    core::{AudioHandle, Command, LocalService},
    keys::{Action, KeyMap},
    library::{self, Library},
    media::QueueItem,
    theme::Theme,
    ui,
};
use std::{
    env, io,
    path::PathBuf,
    time::{Duration, Instant},
};

const HELP: &str = "MUZORYN: reproductor musical en terminal

USO
  muzoryn [archivos o carpetas...]   Abre la interfaz (y reproduce lo indicado)
  muzoryn --daemon [rutas...]        Inicia el daemon de audio sin interfaz
                                    (la interfaz lo inicia sola si no hay uno activo)
  muzoryn ctl <orden>                Controla un daemon activo
                                    (toggle, next, prev, stop, vol+, vol-,
                                     shuffle, repeat, forward, back, quit, status)
  muzoryn hooks [list|add|remove|restore]
                                    Gestiona los hooks (comandos ante eventos del reproductor)
  muzoryn --help | -h                Muestra esta ayuda breve
  muzoryn --man                      Muestra el manual completo
  muzoryn --version                  Muestra la versión instalada

TECLAS DE SALIDA
  w   cierra la interfaz; el daemon sigue reproduciendo (al volver, mismo panel)
  W   cierra la interfaz y detiene el daemon

VARIABLES
  MUZORYN_THEME  tema (nocturne, daylight, matrix, cyberpunk, dracula, nord, gruvbox, tokyo-night, catppuccin, synthwave, oceano, atardecer o ruta a un .toml)
  MUZORYN_KEYS   archivo de atajos
  MUZORYN_SOCKET ruta del socket del daemon
";

const MANUAL: &str = r#"MUZORYN · MANUAL COMPLETO

NAVEGACIÓN
1 Inicio · 2 Biblioteca · 3 Búsqueda · 4 Cola · 5 Álbumes/artistas · 6 Listas
7 Radio · 8 Podcasts · 9 Letras · 0 Audio/EQ · v Vista completa · , Ajustes
↑/↓ selecciona · Enter abre/reproduce · Tab cambia de panel · Esc vuelve.

REPRODUCCIÓN
Espacio pausa/reanuda · n/p siguiente/anterior · ←/→ busca ±5 s
=/+ sube volumen · - baja volumen · z aleatorio · o repetir
c crossfade · g ReplayGain · e preset EQ · t EQ on/off · f favorito.

BIBLIOTECA Y LISTAS
La biblioteca indexa las carpetas music_dirs de settings.toml.
Alt+M abre el navegador para añadir/quitar carpetas, incluidas memorias y discos externos;
en el navegador, Enter entra, s añade la carpeta actual, x quita la raíz actual y Backspace sube.
En la primera ejecución se abre este navegador para elegir dónde está tu música.
Pulsa u para actualizar. Ctrl+N crea lista · F2 renombra · i importa
playlist · Ctrl+E exporta. Formatos: M3U, M3U8, PLS, XSPF, TOML y HTML.

RADIO Y PODCASTS
Radio: Enter reproduce · a añade URL · x elimina · f marca favorita ★.
Tab recorre Mis emisoras, Favoritas, Recientes y Explorar Radio Browser; / busca por nombre o con
country:, language: y genre:; Enter escucha y añade el resultado.
Muestra la canción en vivo si la emisora la envía, el estado (Conectando, En vivo, Reconectando,
No disponible) y reconecta sola si el flujo se corta.
Podcasts: Enter muestra episodios · a añade feed RSS · d descarga un episodio · m marca episodios y d descarga los marcados · D descarga el canal completo
(pide confirmar; D otra vez durante la descarga la cancela) · u actualiza.
Ctrl+D/F3 abre el gestor; ←/→ ajusta allí el máximo de descargas paralelas (1–8).
En Ajustes → Avanzado también se configura con ←/→; se guarda en settings.toml.
/ busca podcasts en español (directorio de Apple Podcasts). Tab alterna entre Mis podcasts y los
capítulos del canal seleccionado. Ctrl+B abre el directorio; ←/→ cambia entre Populares y Categorías;
Esc vuelve a Mis podcasts. Enter en un resultado lo suscribe y abre sus episodios; f suscribe o cancela.
La tienda se elige con podcast_country en settings.toml (por defecto mx).
Letras: usa .lrc junto a la canción; [ y ] ajustan el desfase.

TEMAS Y AYUDA
Ajustes → Temas: ↑/↓ selecciona tema y Enter lo aplica directamente.
T avanza al siguiente tema. ? abre la ayuda original de atajos.
H abre el manual integrado. Esc cierra las ventanas flotantes.

COMANDOS
muzoryn [rutas...]       Abre la app y reproduce archivos/carpetas indicados.
muzoryn --help | -h      Ayuda breve.
muzoryn --man            Este manual completo.
muzoryn --version        Versión instalada.
muzoryn --daemon         Inicia el daemon sin interfaz.
muzoryn ctl <orden>      toggle, next, prev, stop, vol+, vol-, shuffle,
                         repeat, forward, back, quit, status.
w cierra la interfaz y conserva el daemon; W cierra también el daemon.

CONFIGURACIÓN
MUZORYN_THEME selecciona el tema; MUZORYN_KEYS define un archivo de atajos;
MUZORYN_SOCKET define la ruta del socket del daemon.
"#;

// Ajusta el nombre que Linux muestra en /proc/PID/comm y en monitores del sistema.
// El límite de Linux es 15 bytes más el terminador NUL; ambos nombres caben.
#[cfg(target_os = "linux")]
fn set_process_name(name: &str) {
    use std::ffi::CString;
    if let Ok(name) = CString::new(name) {
        // PR_SET_NAME cambia el nombre del hilo/proceso que ejecuta esta llamada.
        unsafe {
            let _ = libc::prctl(libc::PR_SET_NAME, name.as_ptr(), 0, 0, 0);
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn set_process_name(_name: &str) {}

fn config_error(error: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

fn initial_queue(paths: &[PathBuf]) -> Vec<QueueItem> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            files.extend(library::collect_audio_files(std::slice::from_ref(path)));
        } else {
            files.push(path.clone());
        }
    }
    files.iter().map(|p| QueueItem::from_path(p)).collect()
}

fn load_settings() -> io::Result<Settings> {
    let path = config::settings_path();
    let settings = Settings::load(&path).map_err(config_error)?;
    if !path.exists() {
        let _ = settings.save(&path);
    }
    Ok(settings)
}

#[cfg(unix)]
fn run_daemon(paths: Vec<PathBuf>) -> io::Result<()> {
    let settings = load_settings()?;
    let service = LocalService::spawn(settings, initial_queue(&paths));
    let socket = config::socket_path();
    eprintln!("MUZORYN daemon escuchando en {}", socket.display());
    muzoryn::ipc::serve(service, &socket).map_err(config_error)
}

fn run(paths: Vec<PathBuf>) -> io::Result<()> {
    let first_run = !config::settings_path().exists();
    let settings = load_settings()?;
    let theme_source = env::var("MUZORYN_THEME").unwrap_or_else(|_| settings.theme.clone());
    // La configuración inválida se informa antes de entrar en modo raw.
    let theme = Theme::resolve(&theme_source).map_err(config_error)?;
    let keys_path = env::var_os("MUZORYN_KEYS")
        .map(PathBuf::from)
        .unwrap_or_else(|| config::config_dir().join("keys.toml"));
    let keys = if keys_path.exists() || env::var_os("MUZORYN_KEYS").is_some() {
        KeyMap::load(&keys_path).map_err(config_error)?
    } else {
        KeyMap::default()
    };
    let db_path = config::database_path();
    let library = Library::open(&db_path).map_err(config_error)?;

    let queue = initial_queue(&paths);
    let has_paths = !queue.is_empty();
    // El daemon arranca solo con la app; si no se puede, se usa audio integrado.
    #[cfg(unix)]
    let _ = muzoryn::ipc::ensure_daemon(&config::socket_path());
    #[cfg(unix)]
    let remote: Option<Box<dyn AudioHandle>> = muzoryn::ipc::connect(&config::socket_path())
        .ok()
        .map(|r| Box::new(r) as Box<dyn AudioHandle>);
    #[cfg(not(unix))]
    let remote: Option<Box<dyn AudioHandle>> = None;
    let is_remote = remote.is_some();
    let handle: Box<dyn AudioHandle> = match remote {
        Some(handle) => {
            if has_paths {
                let _ = handle.send(Command::Replace {
                    items: queue,
                    start: 0,
                });
            }
            handle
        }
        None => {
            let local = LocalService::spawn(settings.clone(), queue);
            if has_paths {
                let _ = local.send(Command::PlayIndex(0));
            }
            Box::new(local)
        }
    };

    let mut app = App::new(
        settings,
        library,
        Some(db_path),
        theme_source,
        theme,
        is_remote,
    );
    app.keys_help = keys.describe();
    app.settings_path = Some(config::settings_path());
    if is_remote && !has_paths {
        app.restore_view();
    }
    if first_run && !has_paths {
        // En la primera ejecución no asumimos que ~/Music sea la ubicación correcta.
        app.settings.music_dirs.clear();
        app.set_view(muzoryn::app::View::Biblioteca);
        app.open_music_folder_picker();
    } else if app.tracks.is_empty() {
        app.action(Action::Scan);
    }

    let mut terminal = ratatui::init();
    // Primera etapa del soporte de mouse: habilita eventos sin alterar el mapa de teclado.
    let _ = execute!(io::stdout(), EnableMouseCapture, EnableBracketedPaste);
    let result = (|| -> io::Result<()> {
        let interval = Duration::from_millis(66);
        let mut last_mouse_click: Option<(u16, u16, Instant)> = None;
        let mut last_update = Instant::now();
        let mut dirty = true;
        let mut osc_bg: Option<ratatui::style::Color> = None;
        let osc_on = std::env::var_os("MUZORYN_NO_OSC").is_none();
        while !app.quit {
            if last_update.elapsed() >= interval {
                app.update(handle.snapshot());
                last_update = Instant::now();
                dirty = true;
            }
            if dirty {
                // Sincroniza el fondo por defecto del terminal (márgenes/padding) con el tema.
                if osc_on && osc_bg != Some(app.theme.bg) {
                    if let ratatui::style::Color::Rgb(r, g, b) = app.theme.bg {
                        use std::io::Write;
                        let mut o = io::stdout();
                        let _ = write!(o, "\x1b]11;#{r:02x}{g:02x}{b:02x}\x1b\\");
                        let _ = o.flush();
                    }
                    osc_bg = Some(app.theme.bg);
                }
                muzoryn::gfx::begin_frame();
                terminal.draw(|frame| ui::render(frame, &mut app))?;
                dirty = false;
                if muzoryn::gfx::flush(&mut io::stdout())? {
                    terminal.clear()?;
                    dirty = true;
                }
            }
            let timeout = interval.saturating_sub(last_update.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        if app.help {
                            if let Some(action) = keys.action(key) {
                                app.action(action);
                            }
                            dirty = true;
                            continue;
                        }
                        let commands = if app.menu.is_some() {
                            match app.menu_key(key) {
                                Some(action) => app.action(action),
                                None => Vec::new(),
                            }
                        } else if app.manual {
                            app.handle_manual_key(key);
                            Vec::new()
                        } else if app.input_active() {
                            app.handle_text(key)
                        } else if let Some(action) = keys.action(key) {
                            app.action(action)
                        } else {
                            Vec::new()
                        };
                        for command in commands {
                            if let Err(error) = handle.send(command) {
                                app.notify(error);
                            }
                        }
                        dirty = true;
                    }
                    Event::Mouse(mouse) => {
                        // El terminal envía un evento por cada movimiento del puntero (y al soltar o
                        // arrastrar): no hacen nada, así que no se redibuja la interfaz por ellos.
                        if matches!(
                            mouse.kind,
                            MouseEventKind::Moved | MouseEventKind::Up(_) | MouseEventKind::Drag(_)
                        ) {
                            continue;
                        }
                        let area = terminal.get_frame().area();
                        // Con la terminal demasiado pequeña la interfaz no se dibuja: los clics no
                        // deben actuar sobre controles invisibles.
                        if area.width < 70 || area.height < 20 {
                            continue;
                        }
                        let (col, row) = (mouse.column, mouse.row);
                        let left = matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left));
                        let right = matches!(mouse.kind, MouseEventKind::Down(MouseButton::Right));
                        let scroll: Option<i32> = match mouse.kind {
                            MouseEventKind::ScrollUp => Some(-1),
                            MouseEventKind::ScrollDown => Some(1),
                            _ => None,
                        };
                        let mut commands: Vec<Command> = Vec::new();
                        if app.menu.is_some() {
                            // Menú contextual: clic en una fila la ejecuta; fuera o clic derecho lo cierra.
                            if left {
                                let hit = app.menu.as_ref().and_then(|m| {
                                    let inside = col > m.x
                                        && col < m.x + m.w.saturating_sub(1)
                                        && row > m.y
                                        && row <= m.y + m.rows;
                                    inside.then(|| (row - m.y - 1) as usize)
                                });
                                match hit {
                                    Some(r) => {
                                        if let Some(action) = app.menu_take(Some(r)) {
                                            commands = app.action(action);
                                        }
                                    }
                                    None => app.menu = None,
                                }
                            } else if right {
                                app.menu = None;
                            } else if let Some(d) = scroll {
                                app.menu_move(d);
                            }
                        } else if app.help
                            || app.manual
                            || app.dl_window
                            || app.dl_choice.is_some()
                            || app.folder_confirm.is_some()
                        {
                            // Ventanas informativas: rueda desplaza, clic derecho cierra, clic izquierdo
                            // confirma (elección de descarga) o cierra (ayuda y manual).
                            if app.manual {
                                if let Some(d) = scroll {
                                    let code = if d < 0 { KeyCode::Up } else { KeyCode::Down };
                                    app.handle_manual_key(KeyEvent::new(code, KeyModifiers::NONE));
                                } else if left || right {
                                    commands = app.action(Action::Cancel);
                                }
                            } else if let Some(d) = scroll {
                                commands =
                                    app.action(if d < 0 { Action::Up } else { Action::Down });
                            } else if left && app.folder_confirm.is_some() {
                                let (_, accept, cancel) = muzoryn::ui::folder_confirm_layout(area);
                                let at = ratatui::layout::Position::new(col, row);
                                if accept.contains(at) {
                                    commands = app.action(Action::Play);
                                } else if cancel.contains(at) {
                                    commands = app.action(Action::Cancel);
                                }
                            } else if left && app.dl_choice.is_some() {
                                commands = app.action(Action::Play);
                            } else if right || (left && app.help) {
                                commands = app.action(Action::Cancel);
                            }
                        } else if app.directory_picker.is_some()
                            || (app.input.is_some() && app.view != muzoryn::app::View::Busqueda)
                        {
                            // Diálogos de texto y selector de carpetas: mismas teclas, con el mouse.
                            let code = if let Some(d) = scroll {
                                Some(if d < 0 { KeyCode::Up } else { KeyCode::Down })
                            } else if left {
                                Some(KeyCode::Enter)
                            } else if right {
                                Some(KeyCode::Esc)
                            } else {
                                None
                            };
                            if let Some(code) = code {
                                commands = app.handle_text(KeyEvent::new(code, KeyModifiers::NONE));
                            }
                        } else {
                            let body_y = area.y.saturating_add(3);
                            let body_h = area.height.saturating_sub(11);
                            let content_x = if area.width >= 100 {
                                area.x.saturating_add(24)
                            } else {
                                area.x
                            };
                            let content_w = if area.width >= 100 {
                                area.width.saturating_sub(24)
                            } else {
                                area.width
                            };
                            let content =
                                ratatui::layout::Rect::new(content_x, body_y, content_w, body_h);
                            if left {
                                if let Some(view) = ui::navigation_view_at(area, col, row) {
                                    app.set_view(view);
                                    last_mouse_click = None;
                                } else if let (muzoryn::app::View::Ajustes, Some(section)) =
                                    (app.view, ui::settings_section_at(area, col, row))
                                {
                                    app.settings_cur.index = section;
                                    app.settings_cur.state.select(Some(section));
                                    last_mouse_click = None;
                                } else if let Some(position) =
                                    ui::progress_seek_target(&app, area, col, row)
                                {
                                    commands.push(Command::SeekTo(position));
                                    last_mouse_click = None;
                                } else if let Some(target) = ui::volume_target(area, col, row) {
                                    commands
                                        .push(Command::VolumeDelta(target - app.snapshot.volume));
                                    last_mouse_click = None;
                                } else if let Some(action) =
                                    ui::controls_action(&app, area, col, row)
                                {
                                    // Controles visibles del reproductor.
                                    commands = app.action(action);
                                    last_mouse_click = None;
                                } else if app.mouse_select(col, row, content) {
                                    let now = Instant::now();
                                    let double_click = last_mouse_click
                                        .map(|(x, y, at)| {
                                            x == col
                                                && y == row
                                                && now.duration_since(at)
                                                    <= Duration::from_millis(400)
                                        })
                                        .unwrap_or(false);
                                    if double_click {
                                        commands = app.action(Action::Play);
                                        last_mouse_click = None;
                                    } else {
                                        last_mouse_click = Some((col, row, now));
                                    }
                                } else {
                                    last_mouse_click = None;
                                }
                            } else if let Some(d) = scroll {
                                let over_player = row >= area.height.saturating_sub(8)
                                    && row < area.height.saturating_sub(3);
                                let action = match (over_player, d < 0) {
                                    (true, true) => Action::VolumeUp,
                                    (true, false) => Action::VolumeDown,
                                    (false, true) => Action::Up,
                                    (false, false) => Action::Down,
                                };
                                commands = app.action(action);
                                last_mouse_click = None;
                            } else if right {
                                // Clic derecho: selecciona lo señalado y abre el menú con todas las acciones.
                                app.mouse_select(col, row, content);
                                app.open_menu(col, row, area);
                                last_mouse_click = None;
                            }
                        }
                        for command in commands {
                            if let Err(error) = handle.send(command) {
                                app.notify(error);
                            }
                        }
                        dirty = true;
                    }
                    Event::Paste(text) => {
                        let mut commands: Vec<Command> = Vec::new();
                        if app.input.is_some() {
                            // Cuadro de texto abierto: el texto pegado se escribe como antes.
                            for c in text.chars().filter(|c| !c.is_control()) {
                                commands.extend(app.handle_text(KeyEvent::new(
                                    KeyCode::Char(c),
                                    KeyModifiers::NONE,
                                )));
                            }
                        } else if app.directory_picker.is_none()
                            && app.menu.is_none()
                            && !(app.help || app.manual || app.dl_window)
                            && app.dl_choice.is_none()
                            && app.folder_confirm.is_none()
                        {
                            // Arrastrar archivos o carpetas a la terminal llega como rutas pegadas.
                            commands = app.drop_paths(muzoryn::dropped::parse_paths(&text));
                        }
                        for command in commands {
                            if let Err(error) = handle.send(command) {
                                app.notify(error);
                            }
                        }
                        dirty = true;
                    }
                    Event::Resize(_, _) => {
                        muzoryn::gfx::invalidate();
                        dirty = true;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    })();
    let _ = muzoryn::gfx::cleanup(&mut io::stdout());
    let _ = execute!(io::stdout(), DisableBracketedPaste, DisableMouseCapture);
    if std::env::var_os("MUZORYN_NO_OSC").is_none() {
        use std::io::Write;
        let _ = write!(io::stdout(), "\x1b]111\x1b\\");
        let _ = io::stdout().flush();
    }
    ratatui::restore();
    // `W` apaga también el daemon y la próxima vez se abre en Inicio; `w` conserva el panel.
    if app.quit_all {
        app.view = muzoryn::app::View::Inicio;
        app.focus = 0;
    }
    app.save_settings();
    if app.quit_all {
        let _ = handle.send(Command::Shutdown);
        std::thread::sleep(Duration::from_millis(250));
    }
    // Se restaura la terminal antes de esperar al hilo de audio.
    drop(handle);
    result
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    set_process_name(if args.first().map(String::as_str) == Some("--daemon") {
        "muzoryn-daemon"
    } else {
        "muzoryn"
    });
    let outcome = match args.first().map(String::as_str) {
        Some("--help") | Some("-h") => {
            print!("{HELP}");
            Ok(())
        }
        Some("--man") => {
            print!("{MANUAL}");
            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("muzoryn {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        #[cfg(unix)]
        Some("--daemon") => run_daemon(args[1..].iter().map(PathBuf::from).collect()),
        #[cfg(unix)]
        Some("ctl") => match args.get(1) {
            Some(word) => muzoryn::ipc::run_ctl(&config::socket_path(), word)
                .map(|text| println!("{text}"))
                .map_err(config_error),
            None => Err(config_error("Uso: muzoryn ctl <orden>".into())),
        },
        #[cfg(unix)]
        Some("hooks") => muzoryn::hooks::run(&config::settings_path(), &args[1..])
            .map(|text| println!("{}", text.trim_end()))
            .map_err(config_error),
        #[cfg(not(unix))]
        Some("--daemon") | Some("ctl") | Some("hooks") => {
            Err(config_error("El daemon requiere Linux o macOS".into()))
        }
        _ => run(args.iter().map(PathBuf::from).collect()),
    };
    if let Err(error) = outcome {
        eprintln!("MUZORYN: {error}");
        std::process::exit(1);
    }
}
