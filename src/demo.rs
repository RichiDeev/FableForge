// src/demo.rs
//! Proyecto de ejemplo («Mundo de Demostración» / «Demo World»): una historia completa y lista
//! para explorar en el idioma elegido. Si ya existe en la carpeta de historias, solo se abre.

use std::fs;
use std::path::Path;

use egui::{pos2, Color32, Pos2};

use crate::i18n::Language;
use crate::map::brush::{self, BrushParams, TerrainBuffer};
use crate::map::document::{maps_dir, MapDoc, MapStyle, MAP_EXT};
use crate::map::paths::{Material, PathKind, TowerStyle};
use crate::project::{self, Entity, Prop, Trait, KEY_OBJETOS, KEY_PERSONAJES};
use crate::story::{sanitize_folder_name, Story, SEASONS_DIR, STORY_FILE};

/// Texto según el idioma.
fn l(lang: Language, es: &'static str, en: &'static str) -> &'static str {
    match lang {
        Language::Es => es,
        Language::En => en,
    }
}

pub fn demo_title(lang: Language) -> &'static str {
    l(lang, "Mundo de Demostración", "Demo World")
}

/// ¿Ya existe el proyecto de ejemplo en `root`?
#[cfg(test)]
fn exists(root: &Path, lang: Language) -> bool {
    root.join(sanitize_folder_name(demo_title(lang)))
        .join(STORY_FILE)
        .is_file()
}

/// Abre el proyecto de ejemplo; si no existe, lo genera.
pub fn open_or_create(root: &Path, lang: Language) -> Result<Story, String> {
    let dir = root.join(sanitize_folder_name(demo_title(lang)));
    if dir.join(STORY_FILE).is_file() {
        return Story::open(&dir);
    }
    create(root, lang)
}

fn create(root: &Path, lang: Language) -> Result<Story, String> {
    let story = Story::create(
        root,
        demo_title(lang),
        l(
            lang,
            "Un mundo de ejemplo para explorar",
            "A sample world to explore",
        ),
        "FableForge",
    )?;
    chapters(&story, lang)?;
    lore(&story, lang)?;
    let refs = entities(&story, lang)?;
    maps(&story, lang, &refs)?;
    Ok(story)
}

// --------------------------------------------------------------------------- capítulos

fn chapters(story: &Story, lang: Language) -> Result<(), String> {
    // Sustituye la temporada vacía que crea `Story::create`.
    let _ = fs::remove_dir_all(story.path.join(SEASONS_DIR).join("Temporada 1"));
    let season = project::create_season(&story.path, l(lang, "Temporada 1", "Season 1"))?;

    let c1 = project::create_chapter(
        &season,
        l(
            lang,
            "Capítulo 1 - El faro apagado",
            "Chapter 1 - The Dark Lighthouse",
        ),
    )?;
    project::write_chapter(
        &c1,
        l(
            lang,
            "# El faro apagado\n\nPuerto Alba despertó sin luz. Durante trescientos años el **Faro de Cristal** había guiado a los barcos entre los arrecifes, y esa mañana la torre era solo una silueta fría contra la niebla.\n\nLyra Valen subió los doscientos escalones con la mano en la empuñadura. Arriba la esperaba una *grieta* en el cristal, fina como un cabello, y un silencio que no le gustó nada.\n\n> «Si el faro cae, cae la ciudad», le había dicho su madre.\n\nAbajo, en el muelle, los Guardianes del Alba ya encendían antorchas. Faltaban tres días para la marea alta.\n",
            "# The Dark Lighthouse\n\nDawn Harbor woke without light. For three hundred years the **Crystal Lighthouse** had guided ships through the reefs, and that morning the tower was only a cold silhouette against the fog.\n\nLyra Valen climbed the two hundred steps with her hand on her hilt. At the top a *crack* waited in the crystal, thin as a hair, and a silence she did not like at all.\n\n> “If the lighthouse falls, the city falls,” her mother had told her.\n\nDown on the pier, the Dawn Wardens were already lighting torches. Three days remained until the high tide.\n",
        ),
    )?;
    let c2 = project::create_chapter(
        &season,
        l(
            lang,
            "Capítulo 2 - El camino del bosque",
            "Chapter 2 - The Forest Road",
        ),
    )?;
    project::write_chapter(
        &c2,
        l(
            lang,
            "# El camino del bosque\n\nEl camino de tierra se bifurcaba a la salida de la muralla: a la izquierda, el Bosque Susurrante; a la derecha, las Tierras del Faro.\n\nLyra eligió el bosque. Allí vivía Orin, el único artesano que recordaba cómo se templaba el cristal antiguo.\n\n- Llevar la grieta como prueba.\n- No decir nada a los consejeros.\n- Volver antes de la marea.\n\nLas hojas susurraban su nombre. Lyra apretó el paso.\n",
            "# The Forest Road\n\nThe dirt road forked just outside the wall: to the left, the Whispering Forest; to the right, the Lighthouse Lands.\n\nLyra chose the forest. Orin lived there, the only craftsman who remembered how ancient crystal was tempered.\n\n- Bring the crack as proof.\n- Tell nobody on the council.\n- Return before the tide.\n\nThe leaves whispered her name. Lyra quickened her step.\n",
        ),
    )?;
    Ok(())
}

// --------------------------------------------------------------------------- lore

fn lore(story: &Story, lang: Language) -> Result<(), String> {
    let events: [(&str, i64, &str, &str); 3] = [
        (
            l(lang, "La Fundación de Puerto Alba", "The Founding of Dawn Harbor"),
            -300,
            l(lang, "historia", "history"),
            l(
                lang,
                "Pescadores del norte levantan las primeras casas junto a los arrecifes.\n\n**Nota de lore:** el nombre viene del primer amanecer que vieron sin tormenta.",
                "Fishermen from the north raise the first houses beside the reefs.\n\n**Lore note:** the name comes from the first dawn they saw without a storm.",
            ),
        ),
        (
            l(lang, "El Pacto de las Mareas", "The Pact of the Tides"),
            -120,
            l(lang, "política", "politics"),
            l(
                lang,
                "Los Guardianes del Alba juran custodiar el Faro de Cristal a cambio de paso libre por el mar interior.\n\n*Nota:* el pacto se renueva cada cien años.",
                "The Dawn Wardens swear to guard the Crystal Lighthouse in exchange for free passage across the inner sea.\n\n*Note:* the pact is renewed every hundred years.",
            ),
        ),
        (
            l(lang, "La Grieta del Faro", "The Lighthouse Crack"),
            0,
            l(lang, "presente", "present"),
            l(
                lang,
                "Aparece la primera grieta en el cristal. Nadie sabe si fue el tiempo o un sabotaje.\n\n**Pista:** el artesano Orin vive en el Bosque Susurrante.",
                "The first crack appears in the crystal. Nobody knows whether it was time or sabotage.\n\n**Clue:** the craftsman Orin lives in the Whispering Forest.",
            ),
        ),
    ];
    for (title, year, tag, body) in events {
        let ev = project::create_event(&story.path, title, year, tag, None)?;
        fs::write(project::lore_dir(&story.path).join(&ev.file), body)
            .map_err(|e| format!("No se pudo escribir el evento: {e}"))?;
    }
    Ok(())
}

// --------------------------------------------------------------------------- entidades

/// Referencias (`categoría/id`) de las fichas que los mapas vinculan.
struct Refs {
    faction: String,
    object: String,
}

fn prop(k: &str, v: &str) -> Prop {
    Prop {
        key: k.to_owned(),
        value: v.to_owned(),
    }
}

fn tr_(t: &str, text: &str) -> Trait {
    Trait {
        title: t.to_owned(),
        text: text.to_owned(),
    }
}

fn fill(
    story: &Story,
    key: &str,
    name: &str,
    f: impl FnOnce(&mut Entity),
) -> Result<String, String> {
    let id = project::create_entity(&story.path, key, name)?;
    let mut e = project::load_entity(&story.path, key, &id)?;
    f(&mut e);
    project::save_entity(&story.path, key, &id, &e)?;
    Ok(format!("{key}/{id}"))
}

fn entities(story: &Story, lang: Language) -> Result<Refs, String> {
    fill(story, KEY_PERSONAJES, "Lyra Valen", |e| {
        e.age = "27".to_owned();
        e.props = vec![
            prop(
                l(lang, "Facción", "Faction"),
                l(lang, "Guardianes del Alba", "Dawn Wardens"),
            ),
            prop(l(lang, "Rango", "Rank"), l(lang, "Capitana", "Captain")),
            prop(l(lang, "Estado", "Status"), l(lang, "Viva", "Alive")),
            prop(
                l(lang, "Arma", "Weapon"),
                l(lang, "Sable de marea", "Tide saber"),
            ),
        ];
        e.traits = vec![
            tr_(
                l(lang, "Fortalezas", "Strengths"),
                l(
                    lang,
                    "Valiente, buena navegante, terca como un ancla.",
                    "Brave, a fine navigator, stubborn as an anchor.",
                ),
            ),
            tr_(
                l(lang, "Miedos", "Fears"),
                l(
                    lang,
                    "Que la luz del faro no vuelva a encenderse.",
                    "That the lighthouse light never burns again.",
                ),
            ),
        ];
        e.bio = l(
            lang,
            "Hija de la última farera de Puerto Alba. Creció entre escaleras de caracol y cartas de navegación.",
            "Daughter of Dawn Harbor's last lighthouse keeper. She grew up among spiral stairs and sea charts.",
        )
        .to_owned();
    })?;

    let object = fill(
        story,
        KEY_OBJETOS,
        l(lang, "Faro de Cristal", "Crystal Lighthouse"),
        |e| {
            e.props = vec![
                prop(
                    l(lang, "Categoría / Tipo", "Category / Type"),
                    l(lang, "Reliquia", "Relic"),
                ),
                prop(
                    l(lang, "Portador actual", "Current bearer"),
                    l(lang, "Guardianes del Alba", "Dawn Wardens"),
                ),
            ];
            e.traits = vec![tr_(
                l(lang, "Funcionamiento", "How it works"),
                l(
                    lang,
                    "Concentra la luz del amanecer y la proyecta a cien millas.",
                    "It gathers the light of dawn and projects it a hundred miles.",
                ),
            )];
            e.bio = l(
            lang,
            "Torre de cristal templado con una lente que no se ha reemplazado en trescientos años.",
            "A tower of tempered crystal with a lens that has not been replaced in three hundred years.",
        )
        .to_owned();
        },
    )?;

    // Categoría personalizada.
    let cat = project::add_category(&story.path, l(lang, "Facciones", "Factions"))?;
    let faction = fill(
        story,
        &cat.key,
        l(lang, "Guardianes del Alba", "Dawn Wardens"),
        |e| {
            e.props = vec![
                prop(l(lang, "Sede", "Seat"), "Puerto Alba"),
                prop(l(lang, "Líder", "Leader"), "Lyra Valen"),
                prop(
                    l(lang, "Fundación", "Founded"),
                    l(lang, "Año -120", "Year -120"),
                ),
            ];
            e.traits = vec![tr_(
                l(lang, "Lema", "Motto"),
                l(
                    lang,
                    "«Mientras haya luz, hay camino».",
                    "“While there is light, there is a road.”",
                ),
            )];
            e.bio = l(
                lang,
                "Orden marítima que custodia el Faro de Cristal y patrulla los arrecifes.",
                "A maritime order that guards the Crystal Lighthouse and patrols the reefs.",
            )
            .to_owned();
        },
    )?;

    Ok(Refs { faction, object })
}

// --------------------------------------------------------------------------- mapas

fn pts(v: &[(f32, f32)]) -> Vec<Pos2> {
    v.iter().map(|&(x, y)| pos2(x, y)).collect()
}

fn maps(story: &Story, lang: Language, refs: &Refs) -> Result<(), String> {
    let dir = maps_dir(&story.path);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    // --- submapa interior ---
    let inner_name = l(lang, "Interior de Puerto Alba", "Inside Dawn Harbor");
    let inner_file = format!("{}{MAP_EXT}", sanitize_folder_name(inner_name));
    let mut inner = MapDoc::new(inner_name, MapStyle::Atlas, Some([2000.0, 1400.0]));
    let road = inner.object_layer_named("camino");
    let id = inner.add_path(
        PathKind::Camino,
        &pts(&[
            (300.0, 900.0),
            (800.0, 760.0),
            (1200.0, 700.0),
            (1700.0, 560.0),
        ]),
        PathKind::Camino.default_width(),
        false,
        road,
    );
    if let Some(p) = inner.path_mut(id) {
        p.material = Material::Piedra;
    }
    inner.add_zone(
        l(lang, "Plaza del Faro", "Lighthouse Square"),
        &pts(&[
            (1000.0, 560.0),
            (1400.0, 560.0),
            (1400.0, 840.0),
            (1000.0, 840.0),
        ]),
        [0xB8, 0x86, 0x5B],
    );
    inner.add_region(
        l(lang, "Estanque", "Pond"),
        &pts(&[
            (420.0, 380.0),
            (700.0, 340.0),
            (820.0, 480.0),
            (560.0, 560.0),
        ]),
        [0x8D, 0xBB, 0xD0],
    );
    inner.save(&dir.join(&inner_file))?;

    // --- mapa general ---
    let name = l(lang, "Aurelia", "Aurelia");
    let file = format!("{}{MAP_EXT}", sanitize_folder_name(name));
    let map_path = dir.join(&file);
    let mut doc = MapDoc::new(name, MapStyle::Atlas, Some([2000.0, 1400.0]));

    // Terreno raster: una isla pintada con el pincel.
    let mut terrain = TerrainBuffer::new(doc.size);
    let land = doc.style.land();
    let params = BrushParams {
        radius: 130.0,
        hardness: 1.0,
        opacity: 1.0,
        color: Color32::from_rgb(land.r(), land.g(), land.b()),
        erase: false,
    };
    terrain.begin_stroke();
    for p in pts(&[
        (500.0, 600.0),
        (800.0, 450.0),
        (1200.0, 450.0),
        (1500.0, 600.0),
        (1550.0, 850.0),
        (1250.0, 1000.0),
        (850.0, 1000.0),
        (550.0, 850.0),
        (500.0, 600.0),
        (700.0, 700.0),
        (1300.0, 700.0),
        (1000.0, 820.0),
    ]) {
        terrain.stroke_to(p, &params);
    }
    terrain.end_stroke();
    doc.terrain = terrain.save(&brush::terrain_path(&map_path))?;

    let road = doc.object_layer_named("camino");
    // Camino principal con dos bifurcaciones (los ramales nacen sobre nodos del camino).
    let main = doc.add_path(
        PathKind::Camino,
        &pts(&[
            (620.0, 780.0),
            (850.0, 720.0),
            (1000.0, 700.0),
            (1200.0, 690.0),
            (1420.0, 640.0),
        ]),
        PathKind::Camino.default_width(),
        false,
        road,
    );
    let _ = main;
    doc.add_path(
        PathKind::Camino,
        &pts(&[(1000.0, 700.0), (1000.0, 830.0), (1080.0, 930.0)]),
        PathKind::Camino.default_width(),
        true,
        road,
    );
    doc.add_path(
        PathKind::Camino,
        &pts(&[(1200.0, 690.0), (1250.0, 560.0), (1330.0, 480.0)]),
        PathKind::Camino.default_width(),
        false,
        road,
    );
    // Río.
    doc.add_path(
        PathKind::Rio,
        &pts(&[
            (700.0, 480.0),
            (760.0, 580.0),
            (740.0, 720.0),
            (800.0, 880.0),
            (860.0, 1010.0),
        ]),
        PathKind::Rio.default_width(),
        false,
        road,
    );
    // Muralla con torres alrededor de Puerto Alba (polígono cerrado).
    let wall = doc.add_path(
        PathKind::Muralla,
        &pts(&[
            (880.0, 620.0),
            (1120.0, 620.0),
            (1120.0, 780.0),
            (880.0, 780.0),
            (880.0, 620.0),
        ]),
        PathKind::Muralla.default_width(),
        false,
        road,
    );
    if let Some(p) = doc.path_mut(wall) {
        p.tower_style = TowerStyle::Alternada;
        p.tower_every = 120.0;
    }
    // Región vectorial (lago de bordes nítidos).
    doc.add_region(
        l(lang, "Lago Espejo", "Mirror Lake"),
        &pts(&[
            (1250.0, 820.0),
            (1380.0, 790.0),
            (1450.0, 880.0),
            (1350.0, 960.0),
            (1240.0, 920.0),
        ]),
        [0x8D, 0xBB, 0xD0],
    );
    // Zonas: una con submapa interior y ficha de facción, otra con ficha de objeto.
    let city = doc.add_zone(
        "Puerto Alba",
        &pts(&[
            (840.0, 590.0),
            (1160.0, 590.0),
            (1160.0, 810.0),
            (840.0, 810.0),
        ]),
        [0xC9, 0x8B, 0x5A],
    );
    if let Some(z) = doc.zone_mut(city) {
        z.link = Some(inner_file.clone());
        z.entity = Some(refs.faction.clone());
    }
    doc.add_zone(
        l(lang, "Bosque Susurrante", "Whispering Forest"),
        &pts(&[
            (560.0, 560.0),
            (760.0, 520.0),
            (780.0, 700.0),
            (580.0, 740.0),
        ]),
        [0x6F, 0x9A, 0x6B],
    );
    let lights = doc.add_zone(
        l(lang, "Tierras del Faro", "Lighthouse Lands"),
        &pts(&[
            (1260.0, 450.0),
            (1480.0, 560.0),
            (1440.0, 700.0),
            (1260.0, 640.0),
        ]),
        [0xD9, 0xC0, 0x6A],
    );
    if let Some(z) = doc.zone_mut(lights) {
        z.entity = Some(refs.object.clone());
    }
    doc.save(&map_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::document::list_maps;

    #[test]
    fn demo_is_complete_in_both_languages_and_reopens() {
        for lang in [Language::Es, Language::En] {
            let root =
                std::env::temp_dir().join(format!("ff_demo_{lang:?}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            assert!(!exists(&root, lang));
            let story = open_or_create(&root, lang).unwrap();
            assert!(exists(&root, lang));

            let seasons = project::list_seasons(&story.path);
            assert_eq!(seasons.len(), 1);
            assert_eq!(seasons[0].chapters.len(), 2);
            assert_eq!(project::load_timeline(&story.path).len(), 3);
            let cats = project::load_categories(&story.path);
            assert!(cats.iter().any(|c| !c.builtin));
            for c in cats.iter().filter(|c| c.key != "varios") {
                assert!(
                    !project::list_entities(&story.path, &c.key).is_empty(),
                    "{lang:?}: {} vacía",
                    c.key
                );
            }

            let maps = list_maps(&story.path);
            assert_eq!(maps.len(), 2);
            let main = maps
                .iter()
                .find(|m| m.name == l(lang, "Aurelia", "Aurelia"))
                .unwrap();
            let doc = MapDoc::load(&main.path).unwrap();
            assert!(doc.terrain.is_some());
            assert!(doc.paths.iter().any(|p| p.kind == PathKind::Muralla));
            assert!(doc.paths.iter().any(|p| p.kind == PathKind::Rio));
            assert!(doc.paths.len() >= 4);
            assert_eq!(doc.zones.len(), 3);
            assert!(doc
                .zones
                .iter()
                .any(|z| z.link.is_some() && z.entity.is_some()));
            let link = doc.zones.iter().find_map(|z| z.link.clone()).unwrap();
            assert!(maps_dir(&story.path).join(link).is_file());

            // Una segunda llamada abre el mismo proyecto sin duplicarlo.
            let again = open_or_create(&root, lang).unwrap();
            assert_eq!(again.path, story.path);
            let _ = fs::remove_dir_all(&root);
        }
    }
}
