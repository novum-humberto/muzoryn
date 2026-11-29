use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use muzoryn::{
    app::{App, InputMode, View},
    config::Settings,
    core::{Command, Playback, Snapshot},
    keys::Action,
    library::Library,
    theme::Theme,
    ui,
};
use ratatui::{backend::TestBackend, Terminal};
use std::time::Duration;

fn app() -> App {
    let lib = Library::open_memory().unwrap();
    lib.insert_simple(
        "/m/time.flac",
        "Time",
        "Pink Floyd",
        "The Dark Side of the Moon",
        "Rock",
        225,
    )
    .unwrap();
    lib.insert_simple(
        "/m/money.flac",
        "Money",
        "Pink Floyd",
        "The Dark Side of the Moon",
        "Rock",
        383,
    )
    .unwrap();
    lib.insert_simple(
        "/m/nirvana.flac",
        "Lithium",
        "Nirvana",
        "Nevermind",
        "Rock",
        257,
    )
    .unwrap();
    let mut settings = Settings::default();
    settings.podcasts.clear(); // sin red en las pruebas
    let mut app = App::new(
        settings,
        lib,
        None,
        "nocturne".into(),
        Theme::default(),
        false,
    );
    app.keys_help = "Espacio           Pausa / reanudar".into();
    let items: Vec<_> = app.tracks.iter().map(|t| t.to_item()).collect();
    let mut snap = Snapshot::new(items);
    snap.current = Some(0);
    snap.playback = Playback::Playing;
    snap.duration = Some(Duration::from_secs(225));
    snap.position = Duration::from_secs(81);
    snap.spectrum = (0..48).map(|i| i as f32 / 48.0).collect();
    app.update(snap);
    app
}

fn draw(app: &mut App, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| ui::render(f, app)).unwrap();
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..h {
        for x in 0..w {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

fn press(app: &mut App, c: char) -> Vec<Command> {
    app.handle_text(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

#[test]
fn every_view_renders_at_every_size() {
    let mut app = app();
    for view in View::ALL {
        app.set_view(view);
        app.input = None;
        for (w, h) in [
            (160, 48),
            (120, 34),
            (100, 30),
            (80, 24),
            (70, 20),
            (40, 12),
            (1, 1),
        ] {
            let text = draw(&mut app, w, h);
            if w >= 100 && h >= 30 {
                assert!(
                    text.contains(view.title()),
                    "falta el título de {view:?} a {w}x{h}"
                );
            }
        }
    }
}

#[test]
fn wide_layout_shows_sidebar_and_player() {
    let mut app = app();
    let text = draw(&mut app, 140, 40);
    for label in [
        "Inicio",
        "Biblioteca",
        "Búsqueda",
        "Cola",
        "Listas",
        "Radio",
        "Podcasts",
        "Letras",
        "Ajustes",
    ] {
        assert!(text.contains(label), "falta {label}");
    }
    assert!(text.contains("MUZORYN"));
    assert!(text.contains("Time"));
    assert!(text.contains("1:21"));
    assert!(text.contains("3:45"));
}

#[test]
fn small_terminal_shows_notice() {
    let mut app = app();
    assert!(draw(&mut app, 50, 14).contains("Amplía la terminal"));
}

#[test]
fn control_characters_are_removed() {
    assert_eq!(ui::safe_text("a\x1b[31m\nb"), "a[31mb");
}

#[test]
fn help_is_rendered_as_overlay() {
    let mut app = app();
    app.action(Action::Help);
    assert!(draw(&mut app, 120, 34).contains("Ayuda"));
    app.action(Action::Cancel);
    assert!(!app.help);
}

#[test]
fn mouse_navigation_hits_all_twelve_views_including_system() {
    let area = ratatui::layout::Rect::new(0, 0, 140, 40);
    // En el diseño alto, Sistema ocupa las filas 14, 15 y 16 del interior.
    for (row, expected) in [
        (1, View::Inicio),
        (6, View::Listas),
        (9, View::Radio),
        (11, View::Letras),
        (14, View::Audio),
        (15, View::Completa),
        (16, View::Ajustes),
    ] {
        assert_eq!(ui::navigation_view_at(area, 5, 4 + row), Some(expected));
    }
}

#[test]
fn mouse_selects_settings_sections() {
    let area = ratatui::layout::Rect::new(0, 0, 140, 40);
    assert_eq!(ui::settings_section_at(area, 26, 4), Some(0));
    assert_eq!(ui::settings_section_at(area, 26, 10), Some(6));
    assert_eq!(ui::settings_section_at(area, 60, 4), None);
}

#[test]
fn mouse_hits_player_controls_where_they_are_drawn() {
    let app = app();
    let area = ratatui::layout::Rect::new(0, 0, 140, 40);
    let row = 35; // alto - 5
                  // Reproduciendo: el botón central es «❚❚» (4 celdas), no «▶».
    assert_eq!(
        ui::controls_action(&app, area, 2, row),
        Some(Action::Previous)
    );
    assert_eq!(
        ui::controls_action(&app, area, 6, row),
        Some(Action::Toggle)
    );
    assert_eq!(ui::controls_action(&app, area, 10, row), Some(Action::Next));
    assert_eq!(ui::controls_action(&app, area, 13, row), None);
    assert_eq!(
        ui::controls_action(&app, area, 20, row),
        Some(Action::Shuffle)
    );
    assert_eq!(
        ui::controls_action(&app, area, 30, row),
        Some(Action::Repeat)
    );
    assert_eq!(ui::controls_action(&app, area, 60, row), None);
    assert_eq!(ui::controls_action(&app, area, 6, row - 1), None);
}

#[test]
fn mouse_selects_album_tabs_by_their_text() {
    let mut app = app();
    let content = ratatui::layout::Rect::new(24, 3, 116, 29);
    app.set_view(View::Albumes);
    draw(&mut app, 140, 40);
    // «Álbumes» ocupa 25..34 y «Artistas» 35..45: no se reparten el ancho a partes iguales.
    assert!(app.mouse_select(36, 3, content));
    assert_eq!(app.album_tab, 1);
    assert!(!app.mouse_select(100, 3, content));
    assert_eq!(app.album_tab, 1);
}

#[test]
fn mouse_selects_equalizer_band_under_pointer() {
    let mut app = app();
    let content = ratatui::layout::Rect::new(24, 3, 116, 29);
    app.set_view(View::Audio);
    draw(&mut app, 140, 40);
    // Bandas de 7 celdas desde la columna 31 (tras el margen con la escala en dB).
    assert!(app.mouse_select(31 + 7 * 3 + 2, 10, content));
    assert_eq!(app.eq_sel, 3);
    assert!(!app.mouse_select(26, 10, content));
}

#[test]
fn mouse_ignores_search_group_headers() {
    let mut app = app();
    let content = ratatui::layout::Rect::new(24, 3, 116, 29);
    app.action(Action::View3);
    for c in "pink floyd".chars() {
        press(&mut app, c);
    }
    app.handle_text(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    draw(&mut app, 140, 40);
    assert!(!app.mouse_select(30, 7, content)); // «Canciones (2)»
    assert!(app.mouse_select(30, 8, content)); // primera canción
}

#[test]
fn dropped_music_goes_to_queue_and_playlist() {
    let dir = std::env::temp_dir().join(format!("muzoryn-drop-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("suelta uno.mp3"), b"x").unwrap();
    std::fs::write(dir.join("notas.txt"), b"x").unwrap();

    let mut app = app();
    app.action(Action::View4); // Cola
    let paths = muzoryn::dropped::parse_paths(&dir.display().to_string());
    match app.drop_paths(paths.clone()).as_slice() {
        [Command::EnqueueMany(items)] => assert_eq!(items.len(), 1),
        other => panic!("comando inesperado: {other:?}"),
    }

    // En Listas, con Favoritas elegida, no se añade nada y se avisa.
    app.action(Action::View6);
    assert!(app.drop_paths(paths).is_empty());
    // Una ruta inexistente se rechaza sin comandos.
    app.action(Action::View4);
    assert!(app.drop_paths(Vec::new()).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn number_keys_switch_views() {
    let mut app = app();
    app.action(Action::View5);
    assert_eq!(app.view, View::Albumes);
    app.action(Action::View10);
    assert_eq!(app.view, View::Audio);
    app.action(Action::View12);
    assert_eq!(app.view, View::Ajustes);
}

#[test]
fn library_enter_replaces_queue_with_selection() {
    let mut app = app();
    app.action(Action::View2);
    app.action(Action::Play); // pasa al panel de pistas
    app.action(Action::Down);
    let commands = app.action(Action::Play);
    match commands.as_slice() {
        [Command::Replace { items, start }] => {
            assert_eq!(items.len(), 3);
            assert_eq!(*start, 1);
        }
        other => panic!("comando inesperado: {other:?}"),
    }
}

#[test]
fn search_finds_by_artist_and_plays_track() {
    let mut app = app();
    app.action(Action::View3);
    assert!(app.input_active());
    for c in "pink floyd".chars() {
        press(&mut app, c);
    }
    assert_eq!(app.search_total[0], 2);
    assert_eq!(app.search_total[2], 1);
    app.handle_text(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(!app.input_active());
    let commands = app.action(Action::Play);
    assert!(matches!(commands.as_slice(), [Command::Play(_)]));
    assert!(draw(&mut app, 120, 34).contains("Canciones (2)"));
}

#[test]
fn favorites_and_playlists_flow() {
    let mut app = app();
    app.action(Action::View2);
    app.action(Action::Play);
    app.action(Action::Favorite);
    assert_eq!(app.favorites.len(), 1);
    app.action(Action::NewList);
    for c in "Viajes".chars() {
        press(&mut app, c);
    }
    app.handle_text(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(app.playlists.len(), 1);
    assert_eq!(app.list_name(), "Viajes");
    app.action(Action::View2);
    app.action(Action::Play);
    app.action(Action::AddToList);
    app.action(Action::View6);
    assert_eq!(app.list_tracks.len(), 1);
    assert!(draw(&mut app, 120, 34).contains("Viajes"));
}

#[test]
fn equalizer_keys_adjust_band() {
    let mut app = app();
    app.action(Action::View10);
    app.action(Action::SeekForward); // banda 1
    let commands = app.action(Action::Up);
    match commands.as_slice() {
        [Command::SetEq(g)] => {
            assert_eq!(g[1], 1.0);
            assert_eq!(g[0], 0.0);
        }
        other => panic!("comando inesperado: {other:?}"),
    }
    let commands = app.action(Action::EqPreset);
    assert!(matches!(commands.as_slice(), [Command::SetEq(_)]));
}

#[test]
fn queue_edit_commands() {
    let mut app = app();
    app.action(Action::View4);
    app.action(Action::Down);
    assert!(matches!(
        app.action(Action::MoveUp).as_slice(),
        [Command::MoveUp(1)]
    ));
    assert!(matches!(
        app.action(Action::Delete).as_slice(),
        [Command::Remove(0)]
    ));
    assert!(matches!(
        app.action(Action::ClearQueue).as_slice(),
        [Command::Clear]
    ));
}

#[test]
fn transport_actions_map_to_commands() {
    let mut app = app();
    assert!(matches!(
        app.action(Action::Toggle).as_slice(),
        [Command::Toggle]
    ));
    assert!(matches!(
        app.action(Action::Shuffle).as_slice(),
        [Command::ToggleShuffle]
    ));
    assert!(matches!(
        app.action(Action::SeekForward).as_slice(),
        [Command::SeekBy(5)]
    ));
    assert!(matches!(
        app.action(Action::Crossfade).as_slice(),
        [Command::SetCrossfade(3)]
    ));
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, c);
    }
}
fn enter(app: &mut App) {
    app.handle_text(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
}

#[test]
fn add_station_asks_url_then_name() {
    let mut app = app();
    let before = app.settings.stations.len();
    app.action(Action::View7);
    app.action(Action::Enqueue);
    assert_eq!(
        app.input.as_ref().map(|i| i.mode),
        Some(InputMode::AddStation)
    );
    type_text(&mut app, "radio.example.com/live");
    enter(&mut app);
    assert_eq!(
        app.input.as_ref().map(|i| i.mode),
        Some(InputMode::NameStation)
    );
    assert!(draw(&mut app, 100, 30).contains("Nombre de la emisora"));
    app.handle_text(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.input.is_none());
    assert_eq!(app.settings.stations.len(), before);
}

#[test]
fn invalid_url_is_rejected_and_podcast_flow_starts() {
    let mut app = app();
    app.action(Action::View7);
    app.action(Action::AddSource);
    type_text(&mut app, "ftp://x.test");
    enter(&mut app);
    assert!(app.input.is_none());
    app.action(Action::View8);
    app.action(Action::AddSource);
    assert_eq!(
        app.input.as_ref().map(|i| i.mode),
        Some(InputMode::AddPodcast)
    );
}

#[test]
fn removing_a_station_needs_confirmation() {
    let mut app = app();
    let before = app.settings.stations.len();
    app.action(Action::View7);
    app.action(Action::Delete);
    assert_eq!(app.settings.stations.len(), before);
    app.action(Action::Delete);
    assert_eq!(app.settings.stations.len(), before - 1);
}

#[test]
fn detach_keeps_daemon_and_quit_all_stops_it() {
    let mut a = app();
    a.action(Action::Detach);
    assert!(a.quit && !a.quit_all);
    let mut b = app();
    b.action(Action::QuitAll);
    assert!(b.quit && b.quit_all);
}

#[test]
fn reopening_restores_view_and_panel() {
    let mut a = app();
    a.action(Action::View2);
    a.action(Action::Play); // panel de pistas
    assert_eq!((a.view, a.focus), (View::Biblioteca, 1));
    a.save_settings();
    let saved = a.settings.clone();
    let lib = Library::open_memory().unwrap();
    let mut b = App::new(saved, lib, None, "nocturne".into(), Theme::default(), true);
    b.restore_view();
    assert_eq!((b.view, b.focus), (View::Biblioteca, 1));
}

#[test]
fn library_folder_tree_navigates_and_enqueues() {
    use std::path::PathBuf;
    let lib = Library::open_memory().unwrap();
    for (p, t, ar, al) in [
        (
            "/m/Jazz/Nina Simone/Pastel Blues/01.flac",
            "Be My Husband",
            "Nina Simone",
            "Pastel Blues",
        ),
        (
            "/m/Jazz/Nina Simone/Pastel Blues/02.flac",
            "Sinnerman",
            "Nina Simone",
            "Pastel Blues",
        ),
        (
            "/m/Jazz/Louis Armstrong/Hot Fives/01.flac",
            "Heebie Jeebies",
            "Louis Armstrong",
            "Hot Fives",
        ),
        (
            "/m/Rock/Nirvana/Nevermind/01.flac",
            "Lithium",
            "Nirvana",
            "Nevermind",
        ),
    ] {
        lib.insert_simple(p, t, ar, al, "x", 100).unwrap();
    }
    let settings = Settings {
        music_dirs: vec![PathBuf::from("/m")],
        podcasts: Vec::new(),
        ..Settings::default()
    };
    let mut a = App::new(
        settings,
        lib,
        None,
        "nocturne".into(),
        Theme::default(),
        false,
    );
    a.action(Action::View2);
    let names = |a: &App| a.folders.iter().map(|f| f.name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&a), ["Todo", "m", "Jazz", "Rock"]); // raíz desplegada, resto plegado
    a.action(Action::Down);
    a.action(Action::Down); // Jazz
    a.action(Action::SeekForward); // desplegar
    assert_eq!(
        names(&a),
        [
            "Todo",
            "m",
            "Jazz",
            "Louis Armstrong",
            "Nina Simone",
            "Rock"
        ]
    );
    a.action(Action::Down);
    a.action(Action::Down); // Nina Simone (solo ella)
    assert_eq!(a.lib_rows.len(), 2);
    assert!(!a.action(Action::Enqueue).is_empty()); // carpeta entera a la cola
    a.action(Action::SeekBackward); // plegada/sin hijos → sube a Jazz
    assert_eq!(a.folders[a.folder_cur.index].name, "Jazz");
    assert_eq!(a.lib_rows.len(), 3);
    // X pide confirmación; Esc la cancela y no cambia nada.
    a.action(Action::RemoveFolder);
    assert_eq!(a.folder_confirm.as_ref().map(|c| c.count), Some(3));
    assert!(draw(&mut a, 120, 34).contains("NO se borran"));
    a.action(Action::Cancel);
    assert!(a.folder_confirm.is_none());
    assert_eq!(a.tracks.len(), 4);
    // X otra vez + Enter: la carpeta sale de la biblioteca (queda excluida, sin tocar el disco).
    a.action(Action::RemoveFolder);
    a.action(Action::Play);
    assert!(a.folder_confirm.is_none());
    assert_eq!(a.settings.excluded_dirs, vec![PathBuf::from("/m/Jazz")]);
    assert_eq!(a.tracks.len(), 1);
}

#[test]
fn station_favorites_and_sections() {
    let mut app = app();
    app.action(Action::View7);
    assert!(app.action(Action::Favorite).is_empty());
    assert!(app.settings.stations[0].fav);
    app.action(Action::FocusNext); // Favoritas
    assert_eq!(app.radio_visible(), vec![0]);
    assert!(draw(&mut app, 120, 34).contains('★'));
    app.action(Action::Favorite); // la quita desde la propia sección
    assert!(!app.settings.stations[0].fav);
    assert!(app.radio_visible().is_empty());
    assert!(draw(&mut app, 120, 34).contains("Aún no hay favoritas"));
    app.action(Action::FocusNext); // Recientes
    app.action(Action::FocusNext); // Playlists de radio (nueva sección)
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::Playlists);
    assert!(!app.radio_browser_mode);
    app.action(Action::FocusNext); // Explorar Radio Browser
    assert!(app.radio_browser_mode);
    app.action(Action::FocusNext); // vuelve a Todas las emisoras
    assert!(!app.radio_browser_mode);
    assert_eq!(app.radio_visible().len(), app.settings.stations.len());
}

#[test]
fn radio_arrows_move_between_sections_both_ways() {
    let mut app = app();
    app.action(Action::View7);
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::All);
    app.action(Action::SeekForward);
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::Favs);
    app.action(Action::SeekForward);
    app.action(Action::SeekForward);
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::Playlists);
    app.action(Action::SeekForward);
    assert!(app.radio_browser_mode);
    app.action(Action::SeekForward);
    assert!(!app.radio_browser_mode);
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::All);
    app.action(Action::SeekBackward);
    assert!(app.radio_browser_mode);
    app.action(Action::SeekBackward);
    assert_eq!(app.radio_filter, muzoryn::app::RadioFilter::Playlists);
    assert!(!app.radio_browser_mode);
}

#[test]
fn recent_stations_keep_order_and_can_be_cleared_without_deleting() {
    let mut app = app();
    let total = app.settings.stations.len();
    app.action(Action::View7);
    assert!(matches!(app.action(Action::Play).as_slice(), [Command::Play(item)] if item.live));
    app.action(Action::Down);
    app.action(Action::Play);
    app.action(Action::FocusNext); // Favoritas
    app.action(Action::FocusNext); // Recientes
    assert_eq!(app.radio_visible(), vec![1, 0]);
    app.action(Action::Delete); // quita solo del historial
    assert_eq!(app.radio_visible(), vec![0]);
    assert_eq!(app.settings.stations.len(), total);
}

#[test]
fn playing_station_can_be_favorited_from_any_view() {
    let mut app = app();
    let url = app.settings.stations[1].url.clone();
    let mut snap = Snapshot::new(vec![muzoryn::media::QueueItem::stream(
        "Radio", "Jazz", &url, true,
    )]);
    snap.current = Some(0);
    snap.playback = Playback::Playing;
    app.update(snap);
    app.action(Action::View1);
    app.action(Action::Favorite);
    assert!(app.settings.stations[1].fav);
}

#[test]
fn live_player_shows_song_and_connection_state() {
    use muzoryn::core::StreamState;
    let mut app = app();
    let mut snap = Snapshot::new(vec![muzoryn::media::QueueItem::stream(
        "Jazz FM",
        "jazz",
        "https://x.test/s",
        true,
    )]);
    snap.current = Some(0);
    snap.playback = Playback::Playing;
    snap.stream = StreamState::Live;
    snap.now_playing = Some("Miles Davis - So What".into());
    app.update(snap.clone());
    let text = draw(&mut app, 140, 40);
    assert!(text.contains("Miles Davis - So What") && text.contains("En vivo"));
    snap.now_playing = None;
    snap.stream = StreamState::Reconnecting;
    app.update(snap.clone());
    let text = draw(&mut app, 140, 40);
    assert!(text.contains("Jazz FM") && text.contains("Reconectando"));
    snap.stream = StreamState::Unavailable;
    app.update(snap);
    assert!(draw(&mut app, 140, 40).contains("Emisora no disponible"));
}

fn show(title: &str, feed: &str) -> muzoryn::podcast_directory::ShowResult {
    muzoryn::podcast_directory::ShowResult {
        title: title.into(),
        author: "Autora".into(),
        feed_url: feed.into(),
        genre: "Noticias".into(),
        episodes: 120,
    }
}

#[test]
fn podcast_explorer_lists_subscribes_and_navigates_back() {
    use muzoryn::app::PodcastSection;
    let mut app = app();
    app.action(Action::View8);
    app.podcast_browser = true;
    app.podcast_section = PodcastSection::Popular;
    app.shows = vec![
        show("Radio Ambulante", "https://f.test/ra.xml"),
        show("Hoy en la historia", "https://f.test/h.xml"),
    ];
    let text = draw(&mut app, 120, 34);
    assert!(
        text.contains("Radio Ambulante")
            && text.contains("Podcasts más escuchados")
            && text.contains("Populares")
    );
    let before = app.settings.podcasts.len();
    app.action(Action::Favorite);
    assert_eq!(app.settings.podcasts.len(), before + 1);
    assert!(draw(&mut app, 120, 34).contains('✓'));
    app.action(Action::Favorite);
    assert_eq!(app.settings.podcasts.len(), before);

    app.action(Action::SeekForward); // Flecha derecha: Categorías
    assert_eq!(app.podcast_section, PodcastSection::Categories);
    let text = draw(&mut app, 120, 34);
    assert!(
        text.contains("Noticias")
            && text.contains("Crimen real")
            && text.contains("Religión y espiritualidad")
    );
    app.category_open = true; // dentro de una categoría, Esc vuelve a la lista de categorías
    app.action(Action::Cancel);
    assert!(app.podcast_browser && !app.category_open);
    app.action(Action::Cancel); // y otra vez sale del explorador
    assert!(!app.podcast_browser);
}

#[test]
fn opening_an_already_subscribed_show_selects_it() {
    use muzoryn::app::PodcastSection;
    let mut app = app();
    app.action(Action::View8);
    app.settings.podcasts.push(muzoryn::config::PodcastFeed {
        name: "Hoy en la historia".into(),
        url: "https://f.test/h.xml".into(),
    });
    let index = app.settings.podcasts.len() - 1;
    app.episodes.insert(index, Vec::new());
    app.podcast_browser = true;
    app.podcast_section = PodcastSection::Results;
    app.shows = vec![show("Hoy en la historia", "https://f.test/h.xml")];
    assert!(app.action(Action::Play).is_empty());
    assert!(!app.podcast_browser);
    assert_eq!(app.podcast_cur.index, index);
    assert_eq!(app.focus, 1);
}

#[test]
fn download_channel_asks_for_confirmation_first() {
    let mut app = app();
    app.action(Action::View8);
    app.settings.podcasts.push(muzoryn::config::PodcastFeed {
        name: "Canal de prueba".into(),
        url: "https://f.test/c.xml".into(),
    });
    let index = app.settings.podcasts.len() - 1;
    app.podcast_cur.index = index;
    app.episodes.insert(
        index,
        vec![
            muzoryn::feeds::Episode {
                title: "Zzz episodio uno 7391".into(),
                url: "https://f.test/1.mp3".into(),
                ..Default::default()
            },
            muzoryn::feeds::Episode {
                title: "Zzz episodio dos 7391".into(),
                url: "https://f.test/2.mp3".into(),
                ..Default::default()
            },
        ],
    );
    assert!(app.action(Action::DownloadAll).is_empty());
    assert!(
        app.bulk.is_none(),
        "la primera pulsación solo pide confirmar"
    );
    let text = draw(&mut app, 140, 34);
    assert!(text.contains("Pulsa D otra vez") && text.contains("2 episodios"));
    assert!(text.contains("canal completo"));
}

#[test]
fn episode_marks_toggle_count_and_clear() {
    let mut app = app();
    app.action(Action::View8);
    app.settings.podcasts.push(muzoryn::config::PodcastFeed {
        name: "Canal marcas".into(),
        url: "https://f.test/m.xml".into(),
    });
    let index = app.settings.podcasts.len() - 1;
    app.podcast_cur.index = index;
    app.episodes.insert(
        index,
        vec![
            muzoryn::feeds::Episode {
                title: "Marca uno".into(),
                url: "https://f.test/m1.mp3".into(),
                ..Default::default()
            },
            muzoryn::feeds::Episode {
                title: "Marca dos".into(),
                url: "https://f.test/m2.mp3".into(),
                ..Default::default()
            },
        ],
    );
    app.focus = 1;
    app.episode_cur.index = 0;
    app.action(Action::Mark);
    app.episode_cur.index = 1;
    app.action(Action::Mark);
    assert_eq!(app.marked_episode_count(), 2);
    let text = draw(&mut app, 140, 34);
    assert!(
        text.contains("2 marcados") && text.contains("✓"),
        "faltan las marcas:\n{text}"
    );
    app.episode_cur.index = 0;
    app.action(Action::Mark);
    assert_eq!(app.marked_episode_count(), 1, "marcar otra vez desmarca");
    app.action(Action::ClearMarks);
    assert_eq!(app.marked_episode_count(), 0);
}

#[test]
fn podcasts_context_exposes_feed_refresh_shortcut() {
    let mut app = app();
    app.set_view(View::Podcasts);
    let text = draw(&mut app, 120, 34);
    assert!(text.contains("actualizar feed"));
    assert!(text.contains("Pulsa u para cargar el feed"));
}

#[test]
fn podcast_browser_exposes_popular_refresh_shortcut() {
    let mut app = app();
    app.set_view(View::Podcasts);
    app.podcast_browser = true;
    app.podcast_section = muzoryn::app::PodcastSection::Popular;
    let text = draw(&mut app, 120, 34);
    assert!(text.contains("recargar populares"));
}

#[test]
fn compact_download_progress_only_while_downloading_and_toast_floats() {
    let mut app = app();
    app.set_view(View::Podcasts);
    let idle = draw(&mut app, 120, 34);
    assert!(
        !idle.contains("DESCARGAS"),
        "sin descargas no debe verse la barra"
    );
    let id = app.dl.add("Episodio uno", "http://x/1.mp3");
    app.dl.next_to_start();
    app.dl.progress(id, 5_000_000, Some(10_000_000));
    let busy = draw(&mut app, 120, 34);
    assert!(
        busy.contains("50%"),
        "falta el indicador compacto de progreso:\n{busy}"
    );
    assert!(
        !busy.contains("DESCARGAS"),
        "la barra lateral debe conservar el diseño compacto; el detalle está en Ctrl+D"
    );
    app.dl.finish(id);
    app.toast("Descarga terminada · Episodio uno", true);
    let toast = draw(&mut app, 120, 34);
    assert!(
        toast.contains("Descarga terminada"),
        "falta el aviso flotante"
    );
    assert!(!toast.contains("DESCARGAS"));
    for (w, h) in [(100, 30), (80, 24), (70, 20), (40, 12), (1, 1)] {
        draw(&mut app, w, h);
    }
}

#[test]
fn downloads_window_lists_jobs_scrolls_and_closes() {
    let mut app = app();
    app.action(Action::Downloads);
    assert!(app.dl_window);
    assert!(draw(&mut app, 120, 34).contains("No hay descargas"));
    app.action(Action::Cancel);
    assert!(!app.dl_window);
    for i in 0..3 {
        app.dl
            .add(format!("Episodio {i}"), format!("http://x/{i}.mp3"));
    }
    let id = app.dl.next_to_start().unwrap().id;
    app.dl.progress(id, 1_048_576, Some(2_097_152));
    app.action(Action::Downloads);
    let screen = draw(&mut app, 120, 34);
    assert!(screen.contains("Descargas"));
    assert!(screen.contains("Episodio 0") && screen.contains("en cola"));
    assert!(screen.contains("TOTAL") && screen.contains("16%")); // (0,5 + 0 + 0) / 3
    app.action(Action::Down);
    app.action(Action::Down);
    app.action(Action::Down);
    assert_eq!(app.dl_scroll, 2); // tope: última entrada
    app.action(Action::Up);
    assert_eq!(app.dl_scroll, 1);
    app.action(Action::Downloads);
    assert!(!app.dl_window);
}

#[test]
fn downloads_key_is_bound_by_default() {
    let map = muzoryn::keys::KeyMap::default();
    assert_eq!(
        map.action(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::CONTROL)),
        Some(Action::Downloads)
    );
    assert_eq!(
        map.action(KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE)),
        Some(Action::Downloads)
    );
}

fn app_with_episodes(n: usize) -> App {
    let mut app = app();
    app.set_view(View::Podcasts);
    let eps: Vec<muzoryn::feeds::Episode> = (0..n)
        .map(|i| muzoryn::feeds::Episode {
            title: format!("Episodio {i}"),
            url: format!("http://x/{i}.mp3"),
            ..Default::default()
        })
        .collect();
    for ep in &eps {
        app.episode_marks.insert(ep.url.clone());
    }
    app.episodes.insert(app.podcast_cur.index, eps);
    app
}

#[test]
fn download_dialog_opens_for_several_marked_episodes_and_cancel_keeps_marks() {
    let mut app = app_with_episodes(3);
    app.action(Action::Download);
    let choice = app.dl_choice.as_ref().expect("debe abrirse el diálogo");
    assert_eq!(
        (choice.episodes.len(), choice.mode),
        (3, muzoryn::downloads::DownloadMode::Parallel)
    );
    let screen = draw(&mut app, 120, 34);
    assert!(
        screen.contains("Descargar 3 episodios")
            && screen.contains("En paralelo")
            && screen.contains("En cola"),
        "{screen}"
    );
    app.action(Action::Cancel);
    assert!(app.dl_choice.is_none() && app.dl.is_empty());
    assert_eq!(app.marked_episode_count(), 3); // las marcas se conservan
    for (w, h) in [(100, 30), (80, 24), (40, 12), (1, 1)] {
        app.action(Action::Download);
        draw(&mut app, w, h);
        app.action(Action::Cancel);
    }
}

#[test]
fn download_dialog_arrows_toggle_between_parallel_and_queue() {
    use muzoryn::downloads::DownloadMode::*;
    let mut app = app_with_episodes(2);
    app.action(Action::Download);
    app.action(Action::Down);
    assert_eq!(app.dl_choice.as_ref().unwrap().mode, Queue);
    app.action(Action::Up);
    assert_eq!(app.dl_choice.as_ref().unwrap().mode, Parallel);
    app.action(Action::Toggle); // otras teclas se ignoran mientras el diálogo está abierto
    assert!(app.dl_choice.is_some());
}

#[test]
fn context_menu_opens_inside_screen_and_returns_the_clicked_action() {
    let mut app = app();
    let screen = ratatui::layout::Rect::new(0, 0, 100, 30);
    app.action(Action::View4);
    app.open_menu(99, 29, screen);
    let menu = app.menu.as_ref().unwrap();
    assert!(menu.x + menu.w <= screen.right());
    assert!(menu.y + menu.rows + 2 <= screen.bottom());
    assert_eq!(app.menu_take(Some(0)), Some(Action::Play));
    assert!(app.menu.is_none());
}

#[test]
fn context_menu_works_with_keyboard_and_renders_at_minimum_size() {
    let mut app = app();
    app.action(Action::View1);
    app.open_menu(5, 5, ratatui::layout::Rect::new(0, 0, 70, 20));
    let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
    assert_eq!(app.menu_key(key(KeyCode::Down)), None);
    assert_eq!(app.menu.as_ref().unwrap().sel, 1);
    let mut terminal = Terminal::new(TestBackend::new(70, 20)).unwrap();
    terminal.draw(|frame| ui::render(frame, &mut app)).unwrap();
    assert_eq!(app.menu_key(key(KeyCode::Enter)), Some(Action::CycleTheme));
    assert!(app.menu.is_none());
    app.open_menu(5, 5, ratatui::layout::Rect::new(0, 0, 70, 20));
    app.menu_key(key(KeyCode::Esc));
    assert!(app.menu.is_none());
}

#[test]
fn clicking_volume_and_progress_maps_to_targets() {
    let area = ratatui::layout::Rect::new(0, 0, 100, 30);
    assert_eq!(ui::volume_target(area, 84, 23), Some(0.1));
    assert_eq!(ui::volume_target(area, 93, 23), Some(1.0));
    assert_eq!(ui::volume_target(area, 83, 23), None);
    assert_eq!(ui::volume_target(area, 84, 22), None);
    let app = app();
    let target = ui::progress_seek_target(&app, area, 50, 24).unwrap();
    assert!(target > Duration::from_secs(110) && target < Duration::from_secs(118));
    assert_eq!(ui::progress_seek_target(&app, area, 5, 24), None);
    assert_eq!(ui::progress_seek_target(&app, area, 94, 24), None);
    assert_eq!(ui::progress_seek_target(&app, area, 50, 23), None);
}
