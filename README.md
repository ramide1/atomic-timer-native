# Atomic Timer

App Android de gestión de tareas con temporizador Pomodoro, sistema de puntos y análisis de productividad.

**Arquitectura híbrida:** UI en Kotlin/Compose y core en Rust (SQLite, motor del pomodoro y puntos) expuesto por JNI.

## Estructura

```
app/            app Android: UI Compose, ViewModels y alarmas del sistema
crates/
├── core/       dominio, SQLite, motor pomodoro, puntos y estadísticas
└── android/    puente JNI: RustCore.call(method, argsJson) + dispatcher
```

- Toda la lógica y la persistencia viven en `crates/core`.
- `crates/android` expone una única entrada JNI (`call`) con un dispatcher
  testeable en desktop (`Core::dispatch`).
- `app/` solo dibuja, pide permisos y programa alarmas.

## Build

### Rust (core + puente)

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

### Android

Requiere JDK 21, Android SDK 35, NDK 29 y `cargo-ndk`.
`minSdk` es 21: funciona en Android 5+ (incluye TV boxes viejos con Android 7).

```bash
export ANDROID_HOME=/ruta/al/sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/29.0.14206865
export JAVA_HOME=/ruta/a/jdk-21

rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
cargo install cargo-ndk

./gradlew -Dorg.gradle.java.home=$JAVA_HOME assembleDebug
```

La tarea `cargoNdkBuild` de Gradle compila las ABIs `arm64-v8a`,
`armeabi-v7a`, `x86` y `x86_64`, y empaqueta `libatomictimer_android.so` en
`app/src/main/jniLibs`. El APK queda en `app/build/outputs/apk/debug/app-debug.apk`.

Si `gradle.properties` apunta a un JDK de otra máquina, sobreescribilo con
`-Dorg.gradle.java.home=...` como en el ejemplo.

### Firma de release

`assembleRelease` usa la firma de debug si no hay configuración. Para firmar
el APK de release, generá un keystore y creá `keystore.properties` en la raíz
(ambos ignorados por git):

```bash
keytool -genkeypair -v -keystore release.keystore -alias atomictimer \
  -keyalg RSA -keysize 2048 -validity 10000
```

```properties
storeFile=release.keystore
storePassword=...
keyAlias=atomictimer
keyPassword=...
```

```bash
./gradlew -Dorg.gradle.java.home=$JAVA_HOME assembleRelease
```

### Tests de instrumentación

Con un emulador o dispositivo conectado:

```bash
./gradlew -Dorg.gradle.java.home=$JAVA_HOME connectedDebugAndroidTest
```

Los tests usan los string resources, así que no dependen del idioma del
dispositivo.

## Distribución

El APK se publica en GitHub Releases (workflow `.github/workflows/build.yml`).
La publicación en F-Droid está pospuesta.

## Licencia

GPLv3.
