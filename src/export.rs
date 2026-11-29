// src/export.rs
//! Exportación de la historia completa a un único archivo `.md` o `.txt`:
//! temporadas y capítulos en orden y, opcionalmente, el compendio de Entidades y la Cronología.

use std::fs;
use std::path::Path;

use crate::i18n::tr;
use crate::project::{self, Entity};
use crate::story::Story;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Markdown,
    Text,
}

impl Format {
    /// Formato según la extensión elegida (`.txt` → texto plano; cualquier otra → Markdown).
    pub fn from_path(p: &Path) -> Format {
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")) {
            Format::Text
        } else {
            Format::Markdown
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub entities: bool,
    pub timeline: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            entities: true,
            timeline: true,
        }
    }
}

/// Quita la sintaxis Markdown más común para obtener texto plano legible.
pub fn to_plain(md: &str) -> String {
    let mut out = String::new();
    for line in md.lines() {
        let t = line.trim_start();
        let t = t.trim_start_matches('#').trim_start();
        let t = t.strip_prefix("> ").unwrap_or(t);
        let t = t.replace("**", "").replace("__", "").replace('`', "");
        let t = t.replace('*', "");
        out.push_str(&t);
        out.push('\n');
    }
    out
}

struct Doc {
    fmt: Format,
    buf: String,
}

impl Doc {
    fn title(&mut self, level: usize, text: &str) {
        match self.fmt {
            Format::Markdown => {
                self.buf.push_str(&"#".repeat(level));
                self.buf.push(' ');
                self.buf.push_str(text);
                self.buf.push_str("\n\n");
            }
            Format::Text => {
                let t = if level <= 1 {
                    text.to_uppercase()
                } else {
                    text.to_owned()
                };
                self.buf.push_str(&t);
                self.buf.push('\n');
                let ch = match level {
                    1 => '=',
                    2 => '-',
                    _ => '·',
                };
                if level <= 2 {
                    self.buf
                        .push_str(&ch.to_string().repeat(t.chars().count().min(72)));
                    self.buf.push('\n');
                }
                self.buf.push('\n');
            }
        }
    }

    fn body(&mut self, md: &str) {
        let text = match self.fmt {
            Format::Markdown => md.to_owned(),
            Format::Text => to_plain(md),
        };
        let text = text.trim();
        if !text.is_empty() {
            self.buf.push_str(text);
            self.buf.push_str("\n\n");
        }
    }

    fn line(&mut self, key: &str, value: &str) {
        if value.trim().is_empty() {
            return;
        }
        match self.fmt {
            Format::Markdown => self.buf.push_str(&format!("- **{key}:** {value}\n")),
            Format::Text => self.buf.push_str(&format!("  {key}: {value}\n")),
        }
    }
}

fn entity_block(d: &mut Doc, e: &Entity) {
    d.title(3, &e.name);
    if !e.age.trim().is_empty() {
        d.line(tr("Edad"), &e.age);
    }
    for p in &e.props {
        d.line(&p.key, &p.value);
    }
    d.buf.push('\n');
    d.body(&e.bio);
    for t in &e.traits {
        if t.text.trim().is_empty() {
            continue;
        }
        d.title(4, &t.title);
        d.body(&t.text);
    }
}

/// Compila la historia completa en un único texto.
pub fn compile_story(story: &Story, fmt: Format, opts: Options) -> String {
    let root = story.path.as_path();
    let mut d = Doc {
        fmt,
        buf: String::new(),
    };
    d.title(1, &story.meta.title);
    if !story.meta.subtitle.trim().is_empty() {
        d.body(&format!("*{}*", story.meta.subtitle.trim()));
    }
    if !story.meta.author.trim().is_empty() {
        d.body(&crate::i18n::trf("por {}", &[&story.meta.author.trim()]));
    }

    // Capítulos, en orden natural de temporadas y capítulos.
    for season in project::list_seasons(root) {
        if season.chapters.is_empty() {
            continue;
        }
        d.title(2, &season.name);
        for ch in &season.chapters {
            let text = project::read_chapter(&ch.path).unwrap_or_default();
            // Si el capítulo no empieza con su propio título, se antepone el nombre del archivo.
            if !text.trim_start().starts_with('#') {
                d.title(3, &ch.name);
            }
            d.body(&text);
        }
    }

    if opts.timeline {
        let events = project::load_timeline(root);
        if !events.is_empty() {
            d.title(2, tr("Cronología"));
            for ev in events {
                let head = if ev.tag.trim().is_empty() {
                    format!("{} · {}", ev.year, ev.title)
                } else {
                    format!("{} · {} [{}]", ev.year, ev.title, ev.tag)
                };
                d.title(3, &head);
                let body =
                    fs::read_to_string(project::lore_dir(root).join(&ev.file)).unwrap_or_default();
                d.body(&body);
            }
        }
    }

    if opts.entities {
        let mut wrote_head = false;
        for cat in project::load_categories(root) {
            let list = project::list_entities(root, &cat.key);
            if list.is_empty() {
                continue;
            }
            if !wrote_head {
                d.title(2, tr("Entidades"));
                wrote_head = true;
            }
            d.title(3, &crate::i18n::tr_dyn(&cat.label));
            for s in list {
                if let Ok(e) = project::load_entity(root, &cat.key, &s.id) {
                    entity_block(&mut d, &e);
                }
            }
        }
    }

    d.buf.trim_end().to_owned() + "\n"
}

/// Compila y escribe el archivo; el formato lo decide la extensión.
pub fn export_story(story: &Story, path: &Path, opts: Options) -> Result<(), String> {
    let text = compile_story(story, Format::from_path(path), opts);
    fs::write(path, text).map_err(|e| format!("No se pudo exportar: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_strips_markdown() {
        assert_eq!(
            to_plain("# Título\n**negrita** y *cursiva*\n> cita"),
            "Título\nnegrita y cursiva\ncita\n"
        );
    }

    #[test]
    fn exports_chapters_in_order_with_extras() {
        let root = std::env::temp_dir().join(format!("ff_export_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let story = Story::create(&root, "Saga", "Fantasía", "Ana").unwrap();
        let s2 = project::create_season(&story.path, "Temporada 2").unwrap();
        let c = project::create_chapter(&s2, "Final").unwrap();
        project::write_chapter(&c, "# Final\n\nÚltimo.").unwrap();
        let ents = project::create_entity(&story.path, project::KEY_PERSONAJES, "Lyra").unwrap();
        assert!(!ents.is_empty());
        let md = compile_story(&story, Format::Markdown, Options::default());
        assert!(md.starts_with("# Saga"));
        assert!(md.find("Temporada 1").unwrap() < md.find("Temporada 2").unwrap());
        assert!(md.contains("### Lyra"));
        let txt = compile_story(
            &story,
            Format::Text,
            Options {
                entities: false,
                timeline: false,
            },
        );
        assert!(txt.starts_with("SAGA"));
        assert!(!txt.contains("Lyra"));
        let _ = fs::remove_dir_all(&root);
    }
}
