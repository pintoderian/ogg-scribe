# ogg-scribe

Aplicación de escritorio, multiplataforma (Windows, Linux y macOS), que convierte las **notas de voz de WhatsApp** (`.ogg` / `.opus`) en **texto**.

Todo se procesa **en tu equipo**: el audio nunca sale de tu computadora. La transcripción usa [Whisper](https://github.com/openai/whisper) a través de [whisper.cpp](https://github.com/ggerganov/whisper.cpp).

<p align="center">
  <img src="docs/capturas/inicio.png" width="49%" alt="Pantalla inicial con la zona para arrastrar la nota de voz">
  <img src="docs/capturas/transcripcion.png" width="49%" alt="Nota de voz adjunta y transcripción terminada">
</p>

## Características

- Adjunta el audio arrastrándolo a la ventana o con el selector de archivos; se muestra como una tarjeta con nombre, tamaño y duración.
- Idiomas de transcripción: español e inglés (fácil de ampliar).
- Cuatro modelos a elegir (de más rápido a más preciso). Se descargan solos la primera vez.
- El texto se puede editar, copiar al portapapeles o guardar como `.txt`.
- Aceleración por GPU (Metal) en macOS.
- Se puede abrir un audio directamente: `ogg-scribe nota.ogg` (o «Abrir con…» desde el sistema).

## Descargar

Los binarios para cada sistema están en la página de [Releases](https://github.com/pintoderian/ogg-scribe/releases).

## Uso

1. Abre la aplicación.
2. Arrastra una nota de voz (por ejemplo `PTT-20240101-WA0001.ogg`) a la zona de adjunto, o haz clic en ella para buscarla.
3. Elige el idioma y el modelo.
4. Pulsa **Transcribir**.

> En Android las notas de voz están en `WhatsApp/Media/WhatsApp Voice Notes`. También puedes reenviártelas o exportarlas desde el chat.

### Modelos

| Modelo         | Tamaño | Velocidad | Precisión |
| -------------- | ------ | --------- | --------- |
| Tiny           | 75 MB  | ★★★★      | ★         |
| Base (default) | 142 MB | ★★★       | ★★        |
| Small          | 466 MB | ★★        | ★★★       |
| Large v3 Turbo | 547 MB | ★         | ★★★★      |

Se guardan en:

- **Linux:** `~/.local/share/ogg-scribe/models`
- **macOS:** `~/Library/Application Support/ogg-scribe/models`
- **Windows:** `%APPDATA%\ogg-scribe\models`

Para liberar espacio basta con borrar esa carpeta.

## Compilar desde el código

### Requisitos

- [Rust](https://rustup.rs) estable (edición 2024).
- [CMake](https://cmake.org) y un compilador de C/C++ (para whisper.cpp y libopus).
  - **macOS:** `xcode-select --install` y `brew install cmake`
  - **Windows:** Visual Studio Build Tools (C++) y CMake
  - **Linux (Debian/Ubuntu):**
    ```sh
    sudo apt install build-essential cmake clang libxkbcommon-dev libwayland-dev \
      libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev
    ```

### Compilar y ejecutar

```sh
git clone https://github.com/pintoderian/ogg-scribe.git
cd ogg-scribe
cargo run --release
```

El ejecutable queda en `target/release/ogg-scribe` (`ogg-scribe.exe` en Windows).

## Depuración

### Ejecutar en modo debug

```sh
cargo run
```

En modo debug la consola queda visible también en Windows (en release se oculta), así que los `panic!` y mensajes aparecen en la terminal. Para ver la traza completa de un pánico:

```sh
# macOS / Linux
RUST_BACKTRACE=1 cargo run

# Windows (PowerShell)
$env:RUST_BACKTRACE=1; cargo run
```

> whisper.cpp es lento sin optimizaciones. Si sólo quieres depurar la interfaz, usa el modelo **Tiny**, o compila las dependencias optimizadas añadiendo esto a `Cargo.toml`:
>
> ```toml
> [profile.dev.package."*"]
> opt-level = 3
> ```

### Probar el núcleo sin interfaz

El ejemplo `transcribe_file` usa la misma lógica que la app, pero desde la terminal, e imprime cada evento (decodificación, descarga, progreso). Es la forma más rápida de aislar un problema de audio o de transcripción:

```sh
cargo run --example transcribe_file -- ruta/al/audio.ogg es base
# idioma: es | en
# modelo: tiny | base | small | turbo
```

### Depurar con breakpoints (VS Code)

1. Instala las extensiones **rust-analyzer** y **CodeLLDB**.
2. Crea `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Depurar ogg-scribe",
      "cargo": { "args": ["build", "--bin=ogg-scribe"] },
      "env": { "RUST_BACKTRACE": "1" }
    },
    {
      "type": "lldb",
      "request": "launch",
      "name": "Depurar transcribe_file",
      "cargo": { "args": ["build", "--example=transcribe_file"] },
      "args": ["${workspaceFolder}/audio.ogg", "es", "tiny"]
    }
  ]
}
```

3. Pon un breakpoint y pulsa `F5`. Sitios útiles: `TranscriptionWorker::process` (flujo completo) y `OggOpusDecoder::decode` (lectura del audio).

En la terminal también funciona `rust-lldb target/debug/ogg-scribe` (o `rust-gdb` en Linux).

### Tests, formato y lint

```sh
cargo test                                   # pruebas unitarias (incluye accesibilidad de la UI)
cargo fmt                                    # formatea el código
cargo clippy --all-targets -- -D warnings    # lint (igual que en CI)
```

### Actualizar las capturas del README

Las imágenes de `docs/capturas` se generan renderizando la interfaz sin pantalla con [egui_kittest](https://crates.io/crates/egui_kittest):

```sh
cargo test --release capturas -- --ignored
```

### Problemas frecuentes

| Síntoma | Causa / solución |
| --- | --- |
| `cmake not found` al compilar | Instala CMake (ver requisitos). |
| Error de compilación en `whisper-rs-sys` en Linux | Falta `clang` / `libclang-dev`. |
| «Formato no soportado» | Sólo se aceptan `.ogg`, `.opus` y `.oga`. |
| La descarga del modelo falla | Revisa tu conexión; borra el archivo `.part` de la carpeta de modelos y reintenta. |
| El modelo parece corrupto | Borra el `.bin` de la carpeta de modelos; se volverá a descargar. |

## Estructura del proyecto

```
src/
├── main.rs                       # Punto de entrada de la app de escritorio
├── lib.rs                        # Núcleo reutilizable (sin interfaz)
├── error.rs                      # Errores de dominio
├── audio/
│   ├── mod.rs                    # Trait AudioDecoder, selección por extensión y duración
│   └── ogg_opus_decoder.rs       # Ogg/Opus → PCM 16 kHz mono
├── transcription/
│   ├── mod.rs                    # Trait Transcriber
│   ├── language.rs               # Idiomas disponibles (español e inglés)
│   ├── model_catalog.rs          # Modelos de Whisper y sus URLs
│   ├── model_downloader.rs       # Descarga de modelos con progreso
│   └── whisper_transcriber.rs    # Implementación con whisper.cpp
├── service/
│   ├── mod.rs                    # TranscriptionService (hilo en segundo plano)
│   ├── event_sink.rs             # Envío de eventos a la interfaz
│   ├── job_event.rs              # Eventos de progreso y resultado
│   └── transcription_worker.rs   # Orquesta decodificar → modelo → transcribir
└── ui/
    ├── mod.rs
    ├── app_window.rs             # Ventana principal (egui)
    ├── attachment_field.rs       # Componente de adjunto con arrastrar y soltar
    ├── file_actions.rs           # Diálogos nativos abrir/guardar
    ├── formatting.rs             # Formato de tamaños y duraciones
    ├── icons.rs                  # Íconos Phosphor
    └── job_status.rs             # Estado visible del trabajo
examples/
└── transcribe_file.rs            # Uso del núcleo desde la terminal
docs/capturas/                    # Capturas de la interfaz
```

Para añadir un formato nuevo (mp3, m4a…) implementa `AudioDecoder`. Para usar otro motor de reconocimiento, implementa `Transcriber`. Para añadir un idioma, agrega una variante a `Language`.

## Publicar una versión

```sh
git tag v0.1.0
git push origin v0.1.0
```

Integración continua en GitHub Actions, pensada para gastar pocos minutos:

| Workflow | Cuándo corre | Qué hace |
| --- | --- | --- |
| `ci.yml` | Push a `main` o PR **que cambie código** (`src/`, `examples/`, `Cargo.*`) | Formato, clippy y tests sólo en Linux, sin compilar release |
| `release.yml` | Sólo al subir un tag `v*` | Compila release para Linux, Windows y macOS y adjunta los binarios a la release |

Cambios en el README, las capturas u otros documentos no ejecutan nada.

## Licencia

[MIT](LICENSE)
