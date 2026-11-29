//! Rutas soltadas en la terminal.
//!
//! Al arrastrar un archivo o carpeta desde el gestor de archivos, la terminal no envía un
//! «evento de soltar»: pega la ruta como texto. Según la terminal llega como `/ruta/mi\ musica`,
//! `'/ruta/mi musica'`, `"/ruta/mi musica"` o `file:///ruta/mi%20musica`, una por línea o
//! separadas por espacios. Este módulo las convierte en rutas reales.

use std::path::{Path, PathBuf};

/// Convierte el texto pegado en rutas. Solo se devuelven las que existen en el disco.
pub fn parse_paths(text: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // Una línea que ya es una ruta válida se toma tal cual (nombres con espacios sin escapar).
        let whole = clean(line);
        if whole.exists() {
            push_unique(&mut out, whole);
            continue;
        }
        // Varias rutas en una línea: primero con comillas/escapes de shell; si alguna no existe
        // (nombres con espacios sin escapar), se prueba separando en cada «/ruta» nueva.
        let tokens: Vec<PathBuf> = split_shell(line).iter().map(|t| clean(t)).collect();
        let found: Vec<PathBuf> = if tokens.iter().all(|p| p.exists()) {
            tokens
        } else {
            let segments: Vec<PathBuf> = split_at_path_starts(line)
                .iter()
                .map(|t| clean(t))
                .collect();
            let by_segments = segments.iter().filter(|p| p.exists()).count();
            let by_shell = tokens.iter().filter(|p| p.exists()).count();
            if by_segments > by_shell {
                segments
            } else {
                tokens
            }
        };
        for path in found {
            if path.exists() {
                push_unique(&mut out, path);
            }
        }
    }
    out
}

fn push_unique(out: &mut Vec<PathBuf>, path: PathBuf) {
    if !out.contains(&path) {
        out.push(path);
    }
}

/// Separa una línea en cada espacio seguido de una ruta nueva (`/`, `file://` o una comilla + `/`),
/// sin partir los espacios internos de los nombres.
fn split_at_path_starts(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let starts_path = |i: usize| -> bool {
        let rest = &line[i..];
        rest.starts_with('/')
            || rest.starts_with("file://")
            || rest.starts_with("'/")
            || rest.starts_with("\"/")
    };
    let mut parts = Vec::new();
    let mut begin = 0usize;
    for i in 1..bytes.len() {
        let escaped = i >= 2 && bytes[i - 2] == b'\\';
        if bytes[i - 1] == b' ' && bytes[i] != b' ' && starts_path(i) && !escaped {
            parts.push(line[begin..i].trim().to_string());
            begin = i;
        }
    }
    parts.push(line[begin..].trim().to_string());
    parts.retain(|p| !p.is_empty());
    parts
}

/// Quita comillas externas, el prefijo `file://` y los `%XX` de una URI.
fn clean(raw: &str) -> PathBuf {
    let mut text = raw.trim();
    for quote in ['\'', '"'] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            text = &text[1..text.len() - 1];
        }
    }
    if let Some(rest) = text.strip_prefix("file://") {
        // `file://localhost/ruta` y `file:///ruta`.
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        return PathBuf::from(percent_decode(rest));
    }
    PathBuf::from(text)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Separa por espacios respetando comillas simples/dobles y `\` como escape.
fn split_shell(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut started = false;
    let (mut single, mut double, mut escape) = (false, false, false);
    for c in line.chars() {
        if escape {
            current.push(c);
            escape = false;
        } else if c == '\\' && !single {
            escape = true;
            started = true;
        } else if c == '\'' && !double {
            single = !single;
            started = true;
        } else if c == '"' && !single {
            double = !double;
            started = true;
        } else if c.is_whitespace() && !single && !double {
            if started {
                tokens.push(std::mem::take(&mut current));
                started = false;
            }
        } else {
            current.push(c);
            started = true;
        }
    }
    if started {
        tokens.push(current);
    }
    tokens
}

/// `true` si `path` es `root` o está dentro de él.
pub fn is_within(path: &Path, root: &Path) -> bool {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let r = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    p.starts_with(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("muzoryn-drop-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parses_escaped_quoted_and_uri_forms() {
        let dir = temp("forms");
        let song = dir.join("mi canción.mp3");
        fs::write(&song, b"x").unwrap();
        let s = song.to_string_lossy().to_string();
        let escaped = s.replace(' ', "\\ ");
        assert_eq!(parse_paths(&escaped), vec![song.clone()]);
        assert_eq!(parse_paths(&format!("'{s}'")), vec![song.clone()]);
        assert_eq!(parse_paths(&format!("\"{s}\"")), vec![song.clone()]);
        assert_eq!(parse_paths(&s), vec![song.clone()]);
        let uri = format!("file://{}", s.replace(' ', "%20").replace('ó', "%C3%B3"));
        assert_eq!(parse_paths(&uri), vec![song.clone()]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_several_paths_and_ignores_missing_ones() {
        let dir = temp("several");
        let a = dir.join("a.mp3");
        let b = dir.join("b b.flac");
        fs::write(&a, b"x").unwrap();
        fs::write(&b, b"x").unwrap();
        let text = format!(
            "{} {}\n/no/existe.mp3\n{}",
            a.display(),
            b.display().to_string().replace(' ', "\\ "),
            a.display()
        );
        assert_eq!(parse_paths(&text), vec![a, b]);
        assert!(parse_paths("hola mundo").is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_many_unescaped_paths_with_spaces() {
        let dir = temp("unescaped");
        let names = ["01 Mi canción.mp3", "02 Otra más.flac", "03 x.ogg"];
        let mut paths = Vec::new();
        for n in names {
            let p = dir.join(n);
            fs::write(&p, b"x").unwrap();
            paths.push(p);
        }
        let text = paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(parse_paths(&text), paths);
        let uris = paths
            .iter()
            .map(|p| format!("file://{}", p.display().to_string().replace(' ', "%20")))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(parse_paths(&uris), paths);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_twelve_paths_from_several_albums() {
        let dir = temp("twelve");
        let mut paths = Vec::new();
        for album in ["Album Uno", "Album Dos"] {
            fs::create_dir_all(dir.join(album)).unwrap();
            for n in 1..=6 {
                let p = dir.join(album).join(format!("{n:02} pista {n}.mp3"));
                fs::write(&p, b"x").unwrap();
                paths.push(p);
            }
        }
        let text = paths
            .iter()
            .map(|p| p.display().to_string().replace(' ', "\\ "))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(parse_paths(&text).len(), 12);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn is_within_detects_nested_paths() {
        let dir = temp("within");
        let sub = dir.join("sub");
        fs::create_dir_all(&sub).unwrap();
        assert!(is_within(&sub, &dir));
        assert!(is_within(&dir, &dir));
        assert!(!is_within(&dir, &sub));
        let _ = fs::remove_dir_all(&dir);
    }
}
