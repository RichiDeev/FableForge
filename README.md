# FableForge · v0.1.0 (beta)

**ES** — Suite de escritorio 100 % nativa (Rust + egui, sin WebView) para escritores de ficción: editor Markdown, lore y cronología, fichas de entidades y un módulo de Mapas con motor de dibujo propio. Local-first: tus historias son carpetas con archivos reales (Markdown y JSON), sin base de datos.

**EN** — A 100 % native desktop suite (Rust + egui, no WebView) for fiction writers: Markdown editor, lore & timeline, entity sheets and a Maps module with its own drawing engine. Local-first: your stories are plain folders with real files (Markdown and JSON), no database.

- Discord: _próximamente / coming soon_ — https://discord.gg/TU-INVITACION
- itch.io: _próximamente / coming soon_ — https://TU-USUARIO.itch.io/fableforge

---

## Características / Features

| ES | EN |
|---|---|
| Capítulos y temporadas en Markdown | Chapters and seasons in Markdown |
| Lore y línea de tiempo | Lore and timeline |
| Entidades con propiedades y rasgos dinámicos, categorías propias | Entities with dynamic properties and traits, custom categories |
| Mapas: capas, pinceles, terreno, caminos, ríos, murallas con torres, zonas | Maps: layers, brushes, terrain, roads, rivers, walls with towers, zones |
| Zonas vinculadas a submapas y a fichas de entidades | Zones linked to submaps and entity sheets |
| Buscador global `Ctrl+K` | Global search `Ctrl+K` |
| Exportación de la historia a `.md` / `.txt` | Story export to `.md` / `.txt` |
| Proyecto de ejemplo integrado | Built-in demo project |
| Español / English, tema claro y oscuro | Spanish / English, light and dark themes |
| Respaldo `.bak` automático | Automatic `.bak` backups |

## Estructura de carpetas / Folder structure

```
<Mi Historia>/
├── story.json              (+ story.json.bak)
├── 01 - Lore y Cronologia/
├── 02 - Personaje y Objeto/
├── 03 - Mapas/             (*.ffmap.json)
├── 04 - Temporadas/
│   └── Temporada 1/        (capítulos .md)
└── 05 - Medias/
    ├── Mapas/
    ├── Personajes/
    ├── Lore/
    └── Assets/
```

## Controles rápidos / Quick controls

| Acción / Action | Atajo / Shortcut |
|---|---|
| Guía de atajos / Shortcuts guide | `F1` o `?` |
| Buscador global / Global search | `Ctrl+K` |
| Deshacer / Undo | `Ctrl+Z` |
| Rehacer / Redo | `Ctrl+Y` |
| Selección múltiple / Multi-select | `Ctrl+Clic`, recuadro / box |
| Pincel · Borrador · Relleno / Brush · Eraser · Fill | `B` · `E` · `G` |
| Zoom | Rueda / Wheel |
| Mover cámara / Pan | Clic central / Middle click |
| Borrar selección / Delete selection | `Supr` / `Del` |

## Compilación / Build

Requisitos / Requirements: Rust estable (stable), Windows 10/11.

```
cargo run                 # desarrollo / development
cargo test                # pruebas / tests
cargo build --release     # binario optimizado / optimized binary
```

Instalador (opcional) / Installer (optional): compilá `installer/FableForge_Setup.iss` con [Inno Setup](https://jrsoftware.org/isinfo.php) → `dist\FableForge-0.1.0-Setup.exe`.

## Créditos / Credits

Construido sobre [egui / eframe](https://github.com/emilk/egui). Código propio; sin código copiado de PhotoCraft (craft-libs). / Original code; no code copied from PhotoCraft (craft-libs).

## Licencia / License

MIT © 2026 RichiDeev — ver / see [`LICENSE`](LICENSE).
