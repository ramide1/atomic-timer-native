# Atomic Timer

App Android de gestión de tareas con temporizador Pomodoro, sistema de puntos y análisis de productividad.

**Estado: migración en curso.** La v1 está escrita en Kotlin + Compose y se conserva como referencia (tag `kotlin-v1`). La v2 se está reescribiendo en Rust con UI Slint.

## Estructura

```
app/            v1 Kotlin/Compose (referencia, se retira al alcanzar feature parity)
android/        shell Android mínimo para la v2 (Activity, receivers, manifest)
crates/
├── core/       dominio, SQLite, motor pomodoro, puntos, análisis
├── app/        UI Slint compartida (desktop + Android)
└── android/    glue JNI: alarmas, notificaciones, foreground service
ui/             archivos .slint (pantallas y componentes)
```

## Build

### v2 - Rust

```bash
cargo run -p atomictimer-app   # app de escritorio
cargo build
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

### v1 - Kotlin (referencia)

Requiere JDK 21 y Android SDK 35:

```bash
./gradlew assembleDebug
```

Si `gradle.properties` apunta a un JDK de otra máquina, sobreescribilo:

```bash
./gradlew -Dorg.gradle.java.home=/ruta/a/jdk-21 assembleDebug
```

## Distribución

Por ahora el APK se publica en GitHub Releases (el workflow `.github/workflows/build.yml` lo genera en cada push a `main`). La publicación en F-Droid está pospuesta.

## Licencia

GPLv3.
