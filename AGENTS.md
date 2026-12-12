# AGENTS.md — MarkFast

Guía para agentes de código (y humanos) que trabajen en este repo.

## Qué es

MarkFast es un visor/editor de Markdown nativo en Rust, construido sobre
[FastFrame](https://fastframe.dev) ("egui on rails"): los crates `fastframe-*`
dan el shell, las fuentes, los dirs, la escritura atómica de archivos y el
logging; la UI es egui 0.36.2 con renderer glow. Abre `.md` en modo
**Preview** (por defecto) y tiene modo **Edit** con la sintaxis estilizada en
vivo (estilo Typora: los marcadores quedan en el texto). Detalles de producto
en [README.md](README.md).

## Comandos

```sh
cargo build --release          # binario en target/release/markfast.exe
cargo run -- samples/welcome.md
cargo clippy                   # debe quedar en 0 warnings
cargo fmt                      # formato del crate de la app (no de third_party)
powershell -File scripts\install.ps1    # instala + asocia .md (Windows, HKCU)
```

Rust 1.98 (lo fija `rust-toolchain.toml`; rustup lo instala solo).

## Arquitectura en una pasada

```
src/main.rs      entrada: arg CLI, dirs, logging, emoji, shell + ventana
src/app.rs       estado App, un frame = dibujar→acciones→aplicar, teclas
src/viewer.rs    preview: egui_commonmark en un ScrollArea
src/editor.rs    editor: scanner Markdown → LayoutJob cacheado por (texto, ancho)
src/themes.rs    catálogo de temas (System + Folio & Rag) y apply()
src/theme.rs     fuentes (Inter + PT Serif), emoji, image loaders
src/settings.rs  settings.json (serde default, tolera BOM, fallback a default)
```

Regla de frames (del framework): las vistas **no mutan estado prestado**;
emiten `Action`s y se aplican después de dibujar. Las teclas van por
`consume_key` en `handle_input`.

## third_party/ — parches sobre crates.io

`egui`, `epaint` y `egui_commonmark_backend` están vendorizados en las
versiones exactas de crates.io y conectados con `[patch.crates-io]`. Cada
cambio lleva un comentario `MARKFAST PATCH:` explicando qué y por qué:

- `egui`: setter `RichText::expand_bg` (privado upstream)
- `epaint`: itálica con shear ~10° (upstream 25%) y fondos de texto
  redondeados (`add_rounded_colored_rect`)
- `egui_commonmark_backend`: bold real (familia semibold/bold según la cara
  del cuerpo — Inter semibold o PT Serif bold), code pills con ancho propio
  (hair spaces + expand), bloques cercados con el fondo del tema (no el del
  tema syntect), y TextEdit de código que reserva altura en Monospace

Reglas:

1. **No tocar nada en `third_party/` sin un comentario `MARKFAST PATCH`.**
2. Los parches son quirúrgicos: un archivo, mínimo diff. Si subes egui,
   re-copia los crates de la versión nueva y re-aplica cada parche (buscar
   `MARKFAST PATCH` en git log/history sirve de checklist).
3. El crate de la app y `third_party/` compilan con la misma toolchain; el
   `Cargo.lock` de la raíz manda.

## Convenciones

- Comentarios y nombres en inglés, en el estilo del código existente
  (prosa corta, razonamiento del "por qué", no del "qué").
- `#[derive...]`/serde: todo campo nuevo de `Settings` lleva `#[serde(default)]`
  y carga tolerante (BOM, archivo corrupto → default con warn).
- Escrituras de archivos SIEMPRE por `fastframe_file::Writer` (off-thread),
  nunca `std::fs::write` en el hilo de UI.
- Colores/temas: solo en `src/themes.rs`. Nada de `Color32::from_*` sueltos
  en las vistas.
- Windows-first, pero sin APIs Windows-only en `src/` (las de Windows van en
  `scripts/*.ps1` y `build.rs`).

## Antes de terminar un cambio

- `cargo clippy` en 0 warnings, `cargo fmt` aplicado.
- Si tocaste rendering de texto: probar en `samples/inline-test.md` (bold,
  cursiva, code pills, bloques de una y varias líneas).
- Si tocaste temas: probar System + un Folio oscuro y uno claro, y que el
  picker persista en `settings.json`.
- No commitear: `target/`, `reference/`, `reference-notes/`, settings ni
  logs locales (ya están en `.gitignore` — mantenerlo así).
