// src/ui/shortcuts.rs
//! Modal de guía rápida y atajos (`F1`, `?` o el botón de ayuda de la barra lateral).

use egui::{Align, Button, Context, Id, Key, Label, Layout, Modal, RichText, ScrollArea, Vec2};

use crate::i18n::tr;
use crate::theme;

#[derive(Default)]
pub struct Shortcuts {
    pub open: bool,
}

/// (tecla o gesto, descripción), por bloque.
fn sections() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            tr("General"),
            vec![
                ("F1  /  ?", tr("Abrir esta guía")),
                ("Ctrl + K", tr("Búsqueda global rápida")),
                ("Ctrl + Z  /  Ctrl + Y", tr("Deshacer / rehacer")),
                ("Esc", tr("Cerrar ventanas y cancelar")),
            ],
        ),
        (
            tr("Editor de texto"),
            vec![
                ("Ctrl + B", tr("Negrita")),
                ("Ctrl + I", tr("Cursiva")),
                ("Ctrl + Z  /  Ctrl + Y", tr("Deshacer / rehacer")),
                (
                    tr("Autoguardado"),
                    tr("Los cambios se guardan solos al escribir"),
                ),
            ],
        ),
        (
            tr("Editor de mapas · herramientas"),
            vec![
                ("V", tr("Seleccionar")),
                ("H", tr("Mano (mover vista)")),
                ("B", tr("Pincel de terreno")),
                ("E", tr("Borrador de terreno")),
                ("G", tr("Relleno / cubeta")),
                ("C  /  W", tr("Caminos y ríos / Murallas")),
                ("P  /  D", tr("Estampar / Dispersar assets")),
                ("Z  /  T", tr("Zonas / Regiones vectoriales")),
            ],
        ),
        (
            tr("Editor de mapas · controles"),
            vec![
                (tr("Rueda del ratón"), tr("Zoom")),
                (
                    tr("Clic central o derecho + arrastrar"),
                    tr("Mover la cámara"),
                ),
                ("Ctrl + clic", tr("Añadir o quitar de la selección")),
                (
                    tr("Arrastrar en vacío"),
                    tr("Selección por recuadro (Mayús: siempre)"),
                ),
                (
                    tr("Arrastrar un asset del grupo"),
                    tr("Mover todo el grupo"),
                ),
                (
                    tr("Arrastrar zona / muralla / camino"),
                    tr("Mover el elemento completo"),
                ),
                (
                    tr("Doble clic en el borde"),
                    tr("Añadir un vértice en ese punto"),
                ),
                ("R  /  Mayús + R", tr("Rotar 15° (asset o grupo)")),
                ("Supr", tr("Eliminar la selección")),
                (tr("Doble clic / Enter"), tr("Terminar un trazo o zona")),
                (tr("Retroceso"), tr("Quitar el último punto")),
            ],
        ),
    ]
}

impl Shortcuts {
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Atajos globales: `F1` siempre; `?` cuando no se está escribiendo.
    pub fn handle_keys(&mut self, ctx: &Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let pressed =
            ctx.input(|i| i.key_pressed(Key::F1) || (!typing && i.key_pressed(Key::Questionmark)));
        if pressed {
            self.toggle();
        }
    }

    pub fn show(&mut self, ctx: &Context) {
        if !self.open {
            return;
        }
        let mut close = false;
        let modal = Modal::new(Id::unique("shortcuts_modal")).show(ctx, |ui| {
            ui.set_width(640.0);
            ui.label(
                RichText::new(tr("Guía rápida y atajos"))
                    .family(theme::serif())
                    .size(26.0),
            );
            ui.add_space(8.0);
            const KEY_W: f32 = 230.0;
            ScrollArea::vertical()
                .max_height(440.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    // Reserva el ancho de la barra de scroll para que nada quede recortado.
                    ui.set_max_width(ui.available_width() - 14.0);
                    for (title, rows) in sections() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(title).family(theme::serif()).size(18.0));
                        ui.add_space(2.0);
                        for (key, what) in rows {
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 16.0;
                                ui.allocate_ui_with_layout(
                                    Vec2::new(KEY_W, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_width(KEY_W);
                                        ui.add(
                                            Label::new(RichText::new(key).monospace().strong())
                                                .wrap(),
                                        );
                                    },
                                );
                                ui.add(Label::new(what).wrap());
                            });
                            ui.add_space(2.0);
                        }
                    }
                });
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(Button::new(tr("Cerrar")).min_size(Vec2::new(100.0, 32.0)))
                    .clicked()
                {
                    close = true;
                }
            });
        });
        if close || modal.should_close() {
            self.open = false;
        }
    }
}
