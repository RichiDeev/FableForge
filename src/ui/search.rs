// src/ui/search.rs
//! Buscador global rápido (`Ctrl+K`): capítulos, eventos de cronología, entidades y zonas del
//! mapa activo. Enter (o clic) salta directamente al elemento.

use std::fs;
use std::path::PathBuf;

use egui::{
    Align, Button, Color32, Context, Id, Key, Layout, Modal, RichText, ScrollArea, TextEdit, Vec2,
};

use crate::i18n::{tr, tr_dyn, trf};
use crate::project;
use crate::story::Story;
use crate::theme;

const MAX_RESULTS: usize = 40;

/// Destino de un resultado.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Chapter(PathBuf),
    Lore(String),
    Entity { key: String, id: String },
    Zone { map: PathBuf, id: u64 },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Chapter,
    Event,
    Entity,
    Zone,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Chapter => tr("Capítulo"),
            Kind::Event => tr("Evento"),
            Kind::Entity => tr("Entidad"),
            Kind::Zone => tr("Zona"),
        }
    }
}

struct Item {
    kind: Kind,
    title: String,
    sub: String,
    /// Texto original (para el fragmento) y su versión plegada (minúsculas, sin tildes).
    text: String,
    folded: String,
    target: Target,
}

/// Minúsculas y sin tildes, carácter a carácter (conserva las posiciones).
pub fn fold(s: &str) -> String {
    s.chars()
        .map(|c| {
            let l = c.to_lowercase().next().unwrap_or(c);
            match l {
                'á' | 'à' | 'ä' | 'â' => 'a',
                'é' | 'è' | 'ë' | 'ê' => 'e',
                'í' | 'ì' | 'ï' | 'î' => 'i',
                'ó' | 'ò' | 'ö' | 'ô' => 'o',
                'ú' | 'ù' | 'ü' | 'û' => 'u',
                'ñ' => 'n',
                other => other,
            }
        })
        .collect()
}

#[derive(Default)]
pub struct Search {
    open: bool,
    query: String,
    index: Vec<Item>,
    results: Vec<usize>,
    sel: usize,
    first: bool,
}

impl Search {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Abre el buscador y construye el índice de la historia (y de las zonas del mapa abierto).
    pub fn open(&mut self, story: &Story, zones: Option<(PathBuf, String, Vec<(u64, String)>)>) {
        self.index = build_index(story, zones);
        self.query.clear();
        self.results.clear();
        self.sel = 0;
        self.first = true;
        self.open = true;
        self.refilter();
    }

    fn refilter(&mut self) {
        let q = fold(self.query.trim());
        self.results = if q.is_empty() {
            // Sin consulta: los títulos, para explorar.
            (0..self.index.len()).take(MAX_RESULTS).collect()
        } else {
            let mut scored: Vec<(usize, u8)> = self
                .index
                .iter()
                .enumerate()
                .filter_map(|(i, it)| {
                    let title = fold(&it.title);
                    if title.starts_with(&q) {
                        Some((i, 0))
                    } else if title.contains(&q) {
                        Some((i, 1))
                    } else if it.folded.contains(&q) {
                        Some((i, 2))
                    } else {
                        None
                    }
                })
                .collect();
            scored.sort_by_key(|(_, s)| *s);
            scored
                .into_iter()
                .map(|(i, _)| i)
                .take(MAX_RESULTS)
                .collect()
        };
        self.sel = self.sel.min(self.results.len().saturating_sub(1));
    }

    /// Fragmento del texto alrededor de la primera coincidencia.
    fn snippet(&self, it: &Item) -> String {
        let q = fold(self.query.trim());
        if q.is_empty() {
            return it.sub.clone();
        }
        let hay: Vec<char> = it.folded.chars().collect();
        let needle: Vec<char> = q.chars().collect();
        let pos = hay
            .windows(needle.len().max(1))
            .position(|w| w == needle.as_slice());
        match pos {
            Some(p) => {
                let orig: Vec<char> = it.text.chars().collect();
                let a = p.saturating_sub(30);
                let b = (p + needle.len() + 50).min(orig.len());
                let s: String = orig[a..b].iter().collect::<String>().replace('\n', " ");
                format!(
                    "{}{}{}",
                    if a > 0 { "…" } else { "" },
                    s.trim(),
                    if b < orig.len() { "…" } else { "" }
                )
            }
            None => it.sub.clone(),
        }
    }

    /// Dibuja el buscador; devuelve el destino elegido (y se cierra).
    pub fn show(&mut self, ctx: &Context) -> Option<Target> {
        if !self.open {
            return None;
        }
        let mut chosen: Option<Target> = None;
        let mut close = false;
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::Enter),
            )
        });
        if down && self.sel + 1 < self.results.len() {
            self.sel += 1;
        }
        if up {
            self.sel = self.sel.saturating_sub(1);
        }
        if enter {
            chosen = self
                .results
                .get(self.sel)
                .map(|&i| self.index[i].target.clone());
        }

        let weak = ctx.global_style().visuals.weak_text_color();
        let modal = Modal::new(Id::unique("global_search")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.label(
                RichText::new(tr("Buscar"))
                    .family(theme::serif())
                    .size(24.0),
            );
            ui.add_space(8.0);
            let r = ui.add(
                TextEdit::singleline(&mut self.query)
                    .hint_text(tr("Capítulos, cronología, entidades y zonas…"))
                    .desired_width(f32::INFINITY)
                    .margin(Vec2::new(10.0, 8.0)),
            );
            if self.first {
                r.request_focus();
                self.first = false;
            }
            if r.changed() {
                self.sel = 0;
                self.refilter();
            }
            ui.add_space(8.0);
            if self.results.is_empty() {
                ui.label(RichText::new(tr("Sin resultados")).size(13.0).color(weak));
            }
            ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                for (n, &i) in self.results.iter().enumerate() {
                    let it = &self.index[i];
                    let selected = n == self.sel;
                    let snippet = self.snippet(it);
                    let resp = ui
                        .add_sized(
                            [ui.available_width(), 44.0],
                            Button::new("").selected(selected),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    let rect = resp.rect.shrink2(Vec2::new(10.0, 4.0));
                    let p = ui.painter().with_clip_rect(resp.rect);
                    p.text(
                        rect.left_top(),
                        egui::Align2::LEFT_TOP,
                        format!("{} · {}", it.title, it.kind.label()),
                        egui::FontId::proportional(14.5),
                        ui.visuals().text_color(),
                    );
                    p.text(
                        rect.left_bottom(),
                        egui::Align2::LEFT_BOTTOM,
                        snippet,
                        egui::FontId::proportional(12.0),
                        weak,
                    );
                    if selected && (down || up) {
                        resp.scroll_to_me(Some(Align::Center));
                    }
                    if resp.clicked() {
                        chosen = Some(it.target.clone());
                    }
                }
            });
            ui.add_space(10.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(Button::new(tr("Cerrar")).min_size(Vec2::new(90.0, 30.0)))
                    .clicked()
                {
                    close = true;
                }
                ui.label(
                    RichText::new(trf("{} resultados · ↑ ↓ Enter", &[&self.results.len()]))
                        .size(12.0)
                        .color(Color32::from_gray(140)),
                );
            });
        });
        if modal.should_close() {
            close = true;
        }
        if chosen.is_some() || close {
            self.open = false;
        }
        chosen
    }
}

fn build_index(story: &Story, zones: Option<(PathBuf, String, Vec<(u64, String)>)>) -> Vec<Item> {
    let root = story.path.as_path();
    let mut out: Vec<Item> = Vec::new();
    let mut push = |kind, title: String, sub: String, text: String, target| {
        let folded = fold(&format!("{title}\n{text}"));
        out.push(Item {
            kind,
            title,
            sub,
            text,
            folded,
            target,
        });
    };

    for season in project::list_seasons(root) {
        for ch in season.chapters {
            let text = project::read_chapter(&ch.path).unwrap_or_default();
            push(
                Kind::Chapter,
                ch.name.clone(),
                season.name.clone(),
                text,
                Target::Chapter(ch.path.clone()),
            );
        }
    }
    for ev in project::load_timeline(root) {
        let body = fs::read_to_string(project::lore_dir(root).join(&ev.file)).unwrap_or_default();
        push(
            Kind::Event,
            ev.title.clone(),
            trf("Año {}", &[&ev.year]),
            format!("{} {}", ev.tag, body),
            Target::Lore(ev.file.clone()),
        );
    }
    for cat in project::load_categories(root) {
        for s in project::list_entities(root, &cat.key) {
            let Ok(e) = project::load_entity(root, &cat.key, &s.id) else {
                continue;
            };
            let mut text = format!("{} {}", e.age, e.bio);
            for p in &e.props {
                text.push_str(&format!(" {} {}", p.key, p.value));
            }
            for t in &e.traits {
                text.push_str(&format!(" {} {}", t.title, t.text));
            }
            push(
                Kind::Entity,
                e.name.clone(),
                tr_dyn(&cat.label),
                text,
                Target::Entity {
                    key: cat.key.clone(),
                    id: s.id.clone(),
                },
            );
        }
    }
    if let Some((map, map_name, list)) = zones {
        for (id, name) in list {
            push(
                Kind::Zone,
                name,
                map_name.clone(),
                String::new(),
                Target::Zone {
                    map: map.clone(),
                    id,
                },
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_ignores_case_and_accents() {
        assert_eq!(fold("Cañón ÁRBOL"), "canon arbol");
        assert_eq!(fold("Año").chars().count(), 3);
    }

    #[test]
    fn indexes_and_filters_everything() {
        let root = std::env::temp_dir().join(format!("ff_search_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let story = Story::create(&root, "Busca", "", "").unwrap();
        let s = project::list_seasons(&story.path);
        project::write_chapter(&s[0].chapters[0].path, "El dragón dormía bajo la montaña.")
            .unwrap();
        project::create_event(&story.path, "La Caída", -340, "", None).unwrap();
        project::create_entity(&story.path, project::KEY_PERSONAJES, "Lyra").unwrap();
        let mut sr = Search::default();
        sr.open(
            &story,
            Some((
                PathBuf::from("m.ffmap.json"),
                "Mapa".into(),
                vec![(7, "Puerto Dragón".into())],
            )),
        );
        assert_eq!(sr.index.len(), 4);
        sr.query = "DRAGON".into();
        sr.refilter();
        // El capítulo (por contenido) y la zona (por título, primero).
        assert_eq!(sr.results.len(), 2);
        assert!(matches!(
            sr.index[sr.results[0]].target,
            Target::Zone { id: 7, .. }
        ));
        sr.query = "lyra".into();
        sr.refilter();
        assert!(matches!(
            sr.index[sr.results[0]].target,
            Target::Entity { .. }
        ));
        let _ = fs::remove_dir_all(&root);
    }
}
