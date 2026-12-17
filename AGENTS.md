# Atomic Timer

Android native app (Kotlin + Compose) for task scheduling with Pomodoro timer and AI analysis.

## Build

```bash
./gradlew assembleDebug
```

Single module project (`:app`). Gradle wrapper included.

## Java requirement

**JDK 21 required.** System has JDK 25 which is incompatible with AGP. Configured in `gradle.properties`:
```
org.gradle.java.home=D:/jdk/jdk-21.0.12.1+1
```

If building on a new machine, install JDK 21 (Temurin) and update this path.

### Why not JDK 25?

Gradle 9.1+ supports JDK 25, but AGP 9.0 (required for Gradle 9.x) has breaking changes:
- KSP is incompatible with AGP 9.0's built-in Kotlin
- KSP 2.3.0 was just released and doesn't fix this yet
- Workaround `android.builtInKotlin=false` is deprecated and will be removed in AGP 10.0

Track progress: https://github.com/google/ksp/issues/2615

## Architecture

MVVM with three layers under `com.atomictimer`:

- `data/` - Room entities, DAOs, database, repository implementations
- `domain/` - Domain models (plain data classes, no Room annotations)
- `ui/` - Compose screens, ViewModels, theme, navigation

DI via Hilt. Annotation processing uses **KSP** (not kapt).

## Key versions

- minSdk 21 / targetSdk 35 / compileSdk 35
- JVM target 17
- Kotlin 2.0.21 + Compose compiler plugin (Kotlin 2.0 integrated)
- Room 2.6.1 (KSP)
- Hilt 2.51.1 (KSP)
- AGP 8.8.0 / Gradle 8.14

## Conventions

- Domain models are separate from Room entities; map in Repository layer
- Compose Navigation with bottom bar (Calendar, Tasks, Points, Settings)
- Task form is a separate screen without bottom bar (route: `task_form?taskId={id}`)
- Notification channels created in `AtomicTimerApp.onCreate()`
- Date/time helpers in `util/DateUtils.kt`
- Preferences stored via DataStore (`util/PreferencesManager.kt`)

## Emulator

SDK installed at `D:\Android`. To create/start emulator:
```bash
D:\Android\cmdline-tools\latest\bin\avdmanager.bat create avd -n AtomicTimer_Test -k "system-images;android-34;default;x86_64"
D:\Android\emulator\emulator.exe -avd AtomicTimer_Test
D:\Android\platform-tools\adb.exe install -r app/build/outputs/apk/debug/app-debug.apk
D:\Android\platform-tools\adb.exe shell am start -n com.atomictimer/.MainActivity
```

## Testing

No tests implemented yet. Framework: JUnit 4 + Espresso + Compose testing.
