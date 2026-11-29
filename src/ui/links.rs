// src/ui/links.rs
//! Vínculos entre elementos (entidades, capítulos y zonas): editor reutilizable para las fichas
//! y la vista «Vínculos (Nodos)» con nodos arrastrables y conexiones dibujadas.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use egui::{
    vec2, Align2, Button, Color32, ComboBox, CornerRadius, FontId, Frame, Margin, Panel, Rect,
    RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};

use crate::i18n::{tr, trf};
use crate::map::document;
use crate::project::{self, Link, LinkStore, Node, NodeKind};
use crate::story::Story;
use crate::theme;
use crate::ui::search::Target;

const NODE_SIZE: Vec2 = Vec2::new(168.0, 46.0);
const PANEL_W: f32 = 320.0;

// ---------------------------------------------------------------------- salto entre módulos

static REQUEST: Mutex<Option<Target>> = Mutex::new(None);

/// Pide a la app abrir un elemento (la app lo recoge con [`take_request`] cada cuadro).
pub fn request_open(t: Target) {
    if let Ok(mut r) = REQUEST.lock() {
        *r = Some(t);
    }
}

pub fn take_request() -> Option<Target> {
    REQUEST.lock().ok().and_then(|mut r| r.take())
}

/// Destino de salto para una referencia de vínculo.
pub fn target_of(story: &Path, r: &str) -> Option<Target> {
    if let Some(rest) = r.strip_prefix("e:") {
        let (key, id) = rest.split_once('/')?;
        return Some(Target::Entity {
            key: key.to_owned(),
            id: id.to_owned(),
        });
    }
    if let Some(rest) = r.strip_prefix("c:") {
        return Some(Target::Chapter(story.join(rest)));
    }
    if let Some(rest) = r.strip_prefix("z:") {
        let (file, id) = rest.rsplit_once('#')?;
        return Some(Target::Zone {
            map: document::maps_dir(story).join(file),
            id: id.parse().ok()?,
        });
    }
    None
}

/// Etiquetas sugeridas.
pub fn presets() -> [&'static str; 4] {
    [
        tr("Portador de"),
        tr("Pertenece a"),
        tr("Ubicado en"),
        tr("Aparece en"),
    ]
}

fn mutate(story: &Path, f: impl FnOnce(&mut LinkStore)) -> Result<LinkStore, String> {
    let mut store = project::load_links(story);
    f(&mut store);
    project::save_links(story, &store)?;
    Ok(store)
}

fn kind_tag(k: NodeKind) -> &'static str {
    k.label()
}

fn node_title(n: &Node) -> String {
    format!("{} · {} ({})", kind_tag(n.kind), n.label, n.sub)
}

/// Desplegable con buscador para elegir un elemento.
fn node_combo(
    ui: &mut Ui,
    salt: &str,
    nodes: &[Node],
    exclude: Option<&str>,
    cur: &mut Option<String>,
    filter: &mut String,
) {
    let text = cur
        .as_ref()
        .and_then(|r| nodes.iter().find(|n| &n.r == r))
        .map_or_else(|| tr("Elegir elemento…").to_owned(), node_title);
    ComboBox::from_id_salt(salt)
        .width(ui.available_width().min(260.0))
        .selected_text(text)
        .show_ui(ui, |ui| {
            ui.add(
                TextEdit::singleline(filter)
                    .hint_text(tr("Buscar…"))
                    .desired_width(220.0),
            );
            let f = crate::ui::search::fold(filter);
            ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                for n in nodes {
                    if Some(n.r.as_str()) == exclude {
                        continue;
                    }
                    let title = node_title(n);
                    if !f.is_empty() && !crate::ui::search::fold(&title).contains(&f) {
                        continue;
                    }
                    if ui
                        .selectable_label(cur.as_deref() == Some(n.r.as_str()), title)
                        .clicked()
                    {
                        *cur = Some(n.r.clone());
                    }
                }
            });
        });
}

fn label_field(ui: &mut Ui, label: &mut String) {
    ui.add(
        TextEdit::singleline(label)
            .hint_text(tr("Etiqueta (opcional)"))
            .desired_width(f32::INFINITY),
    );
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for p in presets() {
            if ui.small_button(p).clicked() {
                *label = p.to_owned();
            }
        }
    });
}

// ---------------------------------------------------------------------- editor en las fichas

/// Sección «Vínculos» para una ficha (entidad, capítulo o zona).
#[derive(Default)]
pub struct LinkEditor {
    root: Option<PathBuf>,
    me: String,
    store: LinkStore,
    nodes: Vec<Node>,
    loaded_at: f64,
    target: Option<String>,
    label: String,
    filter: String,
    /// `true`: el vínculo llega a esta ficha (origen = el elemento elegido).
    incoming: bool,
    error: Option<String>,
}

impl LinkEditor {
    fn refresh(&mut self, story: &Path, me: &str, now: f64) {
        let changed = self.root.as_deref() != Some(story) || self.me != me;
        if changed {
            self.root = Some(story.to_path_buf());
            self.me = me.to_owned();
            self.nodes = project::all_nodes(story);
            self.target = None;
            self.label.clear();
            self.error = None;
        }
        if changed || now - self.loaded_at > 2.0 {
            self.store = project::load_links(story);
            self.loaded_at = now;
        }
    }

    pub fn show(&mut self, ui: &mut Ui, story: &Path, me: &str) {
        let now = ui.input(|i| i.time);
        self.refresh(story, me, now);
        let weak = ui.visuals().weak_text_color();

        ui.label(
            RichText::new(tr("Vínculos"))
                .family(theme::serif())
                .size(18.0),
        );
        ui.add_space(4.0);

        let names: HashMap<&str, &Node> = self.nodes.iter().map(|n| (n.r.as_str(), n)).collect();
        let mut remove: Option<usize> = None;
        let mut open: Option<String> = None;
        let mine = self.store.touching(me);
        let mut shown = 0;
        for i in mine {
            let l = &self.store.links[i];
            let outgoing = l.from == me;
            let other = if outgoing { &l.to } else { &l.from };
            let Some(n) = names.get(other.as_str()) else {
                continue;
            };
            shown += 1;
            ui.horizontal_wrapped(|ui| {
                let rel = if l.label.is_empty() {
                    "—".to_owned()
                } else {
                    l.label.clone()
                };
                let text = if outgoing {
                    format!("→ {rel} →")
                } else {
                    format!("← {rel} ←")
                };
                ui.label(RichText::new(text).size(12.5).color(weak));
                if ui
                    .link(format!("{} ({})", n.label, n.kind.label()))
                    .on_hover_text(tr("Abrir ficha"))
                    .clicked()
                {
                    open = Some(other.clone());
                }
                if ui
                    .small_button("✕")
                    .on_hover_text(tr("Quitar vínculo"))
                    .clicked()
                {
                    remove = Some(i);
                }
            });
        }
        if shown == 0 {
            ui.label(
                RichText::new(tr("Sin vínculos todavía."))
                    .size(12.5)
                    .color(weak),
            );
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.incoming, false, tr("Esta ficha → destino"));
            ui.selectable_value(&mut self.incoming, true, tr("Origen → esta ficha"));
        });
        node_combo(
            ui,
            "link_target",
            &self.nodes,
            Some(me),
            &mut self.target,
            &mut self.filter,
        );
        label_field(ui, &mut self.label);
        ui.add_space(4.0);
        let can = self.target.is_some();
        let add = ui
            .add_enabled(can, Button::new(tr("Añadir vínculo")))
            .clicked();

        let mut result = None;
        if add {
            if let Some(t) = self.target.clone() {
                let (from, to) = if self.incoming {
                    (t, me.to_owned())
                } else {
                    (me.to_owned(), t)
                };
                let label = self.label.clone();
                result = Some(mutate(story, |s| {
                    s.add(&from, &to, &label);
                }));
            }
        } else if let Some(i) = remove {
            result = Some(mutate(story, |s| s.remove(i)));
        }
        match result {
            Some(Ok(store)) => {
                self.store = store;
                self.loaded_at = now;
                self.error = None;
                if add {
                    self.target = None;
                    self.label.clear();
                }
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
        if let Some(e) = &self.error {
            ui.colored_label(Color32::from_rgb(0xB0, 0x4A, 0x3A), e);
        }
        if let Some(r) = open {
            if let Some(t) = target_of(story, &r) {
                request_open(t);
            }
        }
    }
}

// ---------------------------------------------------------------------- vista de nodos

#[derive(Default)]
pub struct LinksView {
    root: Option<PathBuf>,
    store: LinkStore,
    nodes: Vec<Node>,
    pan: Vec2,
    show_all: bool,
    from: Option<String>,
    to: Option<String>,
    label: String,
    filter_from: String,
    filter_to: String,
    error: Option<String>,
}

impl LinksView {
    pub fn reset(&mut self, story: &Path) {
        *self = Self::default();
        self.root = Some(story.to_path_buf());
        self.reload(story);
    }

    fn reload(&mut self, story: &Path) {
        self.nodes = project::all_nodes(story);
        self.store = project::load_links(story);
        let alive: HashSet<String> = self.nodes.iter().map(|n| n.r.clone()).collect();
        // Solo en memoria: no se borra nada del disco por un mapa que falle al cargar.
        self.store.prune(&alive);
        self.ensure_positions(story);
    }

    /// Refresca el índice al entrar de nuevo a la vista.
    pub fn refresh(&mut self, story: &Path) {
        self.reload(story);
    }

    fn visible_refs(&self) -> Vec<String> {
        if self.show_all {
            return self.nodes.iter().map(|n| n.r.clone()).collect();
        }
        let mut set: HashSet<&str> = HashSet::new();
        for l in &self.store.links {
            set.insert(&l.from);
            set.insert(&l.to);
        }
        self.nodes
            .iter()
            .filter(|n| set.contains(n.r.as_str()))
            .map(|n| n.r.clone())
            .collect()
    }

    /// Da una posición inicial (columna por tipo) a los nodos visibles que no tienen una.
    fn ensure_positions(&mut self, story: &Path) {
        let visible: HashSet<String> = self.visible_refs().into_iter().collect();
        let mut changed = false;
        for kind in [NodeKind::Entity, NodeKind::Chapter, NodeKind::Zone] {
            let col: Vec<&Node> = self
                .nodes
                .iter()
                .filter(|n| n.kind == kind && visible.contains(&n.r))
                .collect();
            let x = match kind {
                NodeKind::Entity => -300.0,
                NodeKind::Chapter => 0.0,
                NodeKind::Zone => 300.0,
            };
            let n_col = col.len() as f32;
            let refs: Vec<(usize, String)> = col
                .iter()
                .enumerate()
                .map(|(i, n)| (i, n.r.clone()))
                .collect();
            for (i, r) in refs {
                if !self.store.positions.contains_key(&r) {
                    let y = (i as f32 - (n_col - 1.0) / 2.0) * 76.0;
                    self.store.positions.insert(r, [x, y]);
                    changed = true;
                }
            }
        }
        if changed {
            self.persist(story);
        }
    }

    /// Guarda solo las posiciones; los vínculos se leen del disco para no perder ninguno.
    fn persist(&mut self, story: &Path) {
        let positions = self.store.positions.clone();
        if let Err(e) = mutate(story, |s| s.positions = positions) {
            self.error = Some(e);
        }
    }

    pub fn show(&mut self, ui: &mut Ui, story: &Story) {
        if self.root.as_deref() != Some(story.path.as_path()) {
            self.reset(&story.path);
        }
        let (side, border, canvas_fill) = {
            let v = ui.visuals();
            (v.faint_bg_color, v.window_stroke.color, v.panel_fill)
        };
        Panel::right("links_panel")
            .exact_size(PANEL_W)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::new()
                    .fill(side)
                    .stroke(Stroke::new(1.0, border))
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| self.side(ui, &story.path));
        egui::CentralPanel::default()
            .frame(Frame::new().fill(canvas_fill))
            .show(ui, |ui| self.canvas(ui, &story.path));
    }

    // ------------------------------------------------------------------ panel derecho

    fn side(&mut self, ui: &mut Ui, story: &Path) {
        let weak = ui.visuals().weak_text_color();
        ui.label(
            RichText::new(tr("Vínculos (Nodos)"))
                .family(theme::serif())
                .size(22.0),
        );
        ui.add_space(8.0);
        ui.label(RichText::new(tr("Nuevo vínculo")).size(13.5));
        ui.label(RichText::new(tr("Origen")).size(12.0).color(weak));
        node_combo(
            ui,
            "lv_from",
            &self.nodes,
            None,
            &mut self.from,
            &mut self.filter_from,
        );
        ui.label(RichText::new(tr("Etiqueta")).size(12.0).color(weak));
        label_field(ui, &mut self.label);
        ui.label(RichText::new(tr("Destino")).size(12.0).color(weak));
        node_combo(
            ui,
            "lv_to",
            &self.nodes,
            self.from.as_deref(),
            &mut self.to,
            &mut self.filter_to,
        );
        ui.add_space(6.0);
        let can = self.from.is_some() && self.to.is_some() && self.from != self.to;
        if ui
            .add_enabled(can, Button::new(tr("Añadir vínculo")))
            .clicked()
        {
            if let (Some(f), Some(t)) = (self.from.clone(), self.to.clone()) {
                let label = self.label.clone();
                match mutate(story, |s| {
                    s.add(&f, &t, &label);
                }) {
                    Ok(_) => {
                        self.label.clear();
                        self.to = None;
                        self.error = None;
                        self.reload(story);
                    }
                    Err(e) => self.error = Some(e),
                }
            }
        }
        if let Some(e) = &self.error {
            ui.colored_label(Color32::from_rgb(0xB0, 0x4A, 0x3A), e);
        }

        ui.add_space(10.0);
        ui.separator();
        if ui
            .checkbox(&mut self.show_all, tr("Mostrar todos los elementos"))
            .changed()
        {
            self.ensure_positions(story);
        }
        ui.add_space(6.0);
        ui.label(RichText::new(trf("Vínculos ({})", &[&self.store.links.len()])).size(13.5));
        let names: HashMap<&str, &Node> = self.nodes.iter().map(|n| (n.r.as_str(), n)).collect();
        let mut remove: Option<Link> = None;
        let mut open: Option<String> = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for l in &self.store.links {
                    let (Some(a), Some(b)) = (names.get(l.from.as_str()), names.get(l.to.as_str()))
                    else {
                        continue;
                    };
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(&a.label).clicked() {
                            open = Some(l.from.clone());
                        }
                        let rel = if l.label.is_empty() {
                            "→".to_owned()
                        } else {
                            format!("— {} →", l.label)
                        };
                        ui.label(RichText::new(rel).size(12.5).color(weak));
                        if ui.link(&b.label).clicked() {
                            open = Some(l.to.clone());
                        }
                        if ui
                            .small_button("✕")
                            .on_hover_text(tr("Quitar vínculo"))
                            .clicked()
                        {
                            remove = Some(l.clone());
                        }
                    });
                }
            });
        if let Some(l) = remove {
            match mutate(story, |s| s.links.retain(|x| *x != l)) {
                Ok(_) => self.reload(story),
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(r) = open {
            if let Some(t) = target_of(story, &r) {
                request_open(t);
            }
        }
    }

    // ------------------------------------------------------------------ lienzo

    fn canvas(&mut self, ui: &mut Ui, story: &Path) {
        let rect = ui.available_rect_before_wrap();
        let bg = ui.allocate_rect(rect, Sense::click_and_drag());
        if bg.dragged() {
            self.pan += bg.drag_delta();
        }
        let painter = ui.painter_at(rect);
        let (text, weak, accent, node_fill, stroke_c) = {
            let v = ui.visuals();
            (
                v.widgets.noninteractive.fg_stroke.color,
                v.weak_text_color(),
                v.selection.bg_fill,
                v.extreme_bg_color,
                v.window_stroke.color,
            )
        };
        let origin = rect.center() + self.pan;
        let visible = self.visible_refs();
        if visible.is_empty() {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                tr("Aún no hay vínculos. Créalos desde el panel o desde las fichas de Entidades, Capítulos y Zonas."),
                FontId::proportional(14.0),
                weak,
            );
            return;
        }
        let rects: HashMap<&str, Rect> = visible
            .iter()
            .filter_map(|r| {
                let p = self.store.positions.get(r)?;
                Some((
                    r.as_str(),
                    Rect::from_center_size(origin + vec2(p[0], p[1]), NODE_SIZE),
                ))
            })
            .collect();

        // Conexiones (debajo de los nodos).
        let hover_ref = ui
            .input(|i| i.pointer.hover_pos())
            .and_then(|p| rects.iter().find(|(_, r)| r.contains(p)).map(|(k, _)| *k));
        for l in &self.store.links {
            let (Some(a), Some(b)) = (rects.get(l.from.as_str()), rects.get(l.to.as_str())) else {
                continue;
            };
            let hot = hover_ref.is_some_and(|h| h == l.from || h == l.to);
            let col = if hot { text } else { weak };
            let (p0, p1) = (edge_point(*a, b.center()), edge_point(*b, a.center()));
            painter.line_segment([p0, p1], Stroke::new(if hot { 2.0 } else { 1.4 }, col));
            let dir = (p1 - p0).normalized();
            if dir.is_finite() {
                let n = vec2(-dir.y, dir.x);
                painter.add(Shape::convex_polygon(
                    vec![p1, p1 - dir * 11.0 + n * 5.5, p1 - dir * 11.0 - n * 5.5],
                    col,
                    Stroke::NONE,
                ));
            }
            if !l.label.is_empty() {
                let mid = p0 + (p1 - p0) * 0.5;
                let g = painter.layout_no_wrap(l.label.clone(), FontId::proportional(12.0), col);
                let r = Rect::from_center_size(mid, g.size() + vec2(10.0, 4.0));
                painter.rect_filled(r, CornerRadius::same(4), ui.visuals().panel_fill);
                painter.rect_stroke(
                    r,
                    CornerRadius::same(4),
                    Stroke::new(1.0, stroke_c),
                    StrokeKind::Inside,
                );
                painter.galley(r.center() - g.size() / 2.0, g, col);
            }
        }

        // Nodos.
        let by_ref: HashMap<&str, &Node> = self.nodes.iter().map(|n| (n.r.as_str(), n)).collect();
        let mut moved: Option<(String, Vec2)> = None;
        let mut stopped = false;
        let mut open: Option<String> = None;
        for r in &visible {
            let (Some(nr), Some(node)) = (rects.get(r.as_str()), by_ref.get(r.as_str())) else {
                continue;
            };
            let id = ui.scope_id().with(("node", r.as_str()));
            let resp = ui.interact(*nr, id, Sense::click_and_drag());
            if resp.dragged() {
                moved = Some((r.clone(), resp.drag_delta()));
            }
            if resp.drag_stopped() {
                stopped = true;
            }
            if resp.clicked() {
                open = Some(r.clone());
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let hot = resp.hovered() || resp.dragged();
            painter.rect_filled(*nr, CornerRadius::same(6), node_fill);
            painter.rect_stroke(
                *nr,
                CornerRadius::same(6),
                Stroke::new(
                    if hot { 2.0 } else { 1.0 },
                    if hot { accent } else { stroke_c },
                ),
                StrokeKind::Inside,
            );
            let clip = painter.with_clip_rect(nr.shrink2(vec2(8.0, 0.0)));
            clip.text(
                nr.left_top() + vec2(10.0, 7.0),
                Align2::LEFT_TOP,
                node.kind.label().to_uppercase(),
                FontId::proportional(9.5),
                weak,
            );
            clip.text(
                nr.left_top() + vec2(10.0, 21.0),
                Align2::LEFT_TOP,
                &node.label,
                FontId::new(15.0, theme::serif()),
                text,
            );
        }
        if let Some((r, d)) = moved {
            if let Some(p) = self.store.positions.get_mut(&r) {
                p[0] += d.x;
                p[1] += d.y;
            }
        }
        if stopped {
            self.persist(story);
        }
        if let Some(r) = open {
            if let Some(t) = target_of(story, &r) {
                request_open(t);
            }
        }
        // Ayuda mínima.
        painter.text(
            rect.left_bottom() + vec2(12.0, -10.0),
            Align2::LEFT_BOTTOM,
            tr("Arrastra los nodos para ordenarlos · clic para abrir la ficha · arrastra el fondo para mover la vista"),
            FontId::proportional(11.5),
            weak,
        );
    }
}

/// Punto del borde de `r` en la dirección de `toward` desde su centro.
fn edge_point(r: Rect, toward: egui::Pos2) -> egui::Pos2 {
    let c = r.center();
    let d = toward - c;
    if d.length() < 1e-3 {
        return c;
    }
    let sx = if d.x.abs() > 1e-3 {
        (r.width() / 2.0) / d.x.abs()
    } else {
        f32::INFINITY
    };
    let sy = if d.y.abs() > 1e-3 {
        (r.height() / 2.0) / d.y.abs()
    } else {
        f32::INFINITY
    };
    c + d * sx.min(sy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn target_refs_roundtrip() {
        let root = Path::new("/h");
        assert_eq!(
            target_of(root, "e:personajes/ab"),
            Some(Target::Entity {
                key: "personajes".into(),
                id: "ab".into()
            })
        );
        assert_eq!(
            target_of(root, "z:Mapa.ffmap.json#7"),
            Some(Target::Zone {
                map: document::maps_dir(root).join("Mapa.ffmap.json"),
                id: 7
            })
        );
        assert_eq!(
            target_of(root, "c:04 - Temporadas/T1/Uno.md"),
            Some(Target::Chapter(root.join("04 - Temporadas/T1/Uno.md")))
        );
        assert_eq!(target_of(root, "x:1"), None);
    }

    #[test]
    fn edge_point_lies_on_border() {
        let r = Rect::from_center_size(pos2(0.0, 0.0), vec2(100.0, 40.0));
        let p = edge_point(r, pos2(500.0, 0.0));
        assert!((p.x - 50.0).abs() < 0.01 && p.y.abs() < 0.01);
        let q = edge_point(r, pos2(0.0, -300.0));
        assert!((q.y + 20.0).abs() < 0.01);
    }
}
