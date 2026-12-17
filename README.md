# Atomic Timer - Fase 1 completada

## Estructura del proyecto
```
com.atomictimer/
├── data/
│   ├── local/          # Room DB, DAOs, Entities
│   ├── model/          # (reservado para modelos de red)
│   └── repository/     # Implementación repos
├── di/                 # Módulos Hilt
├── domain/
│   ├── model/          # Modelos de negocio
│   └── repository/     # (interfaces futuras)
├── service/            # BootReceiver
├── ui/
│   ├── components/     # Componentes reutilizables
│   ├── navigation/     # NavGraph
│   ├── screens/
│   │   ├── calendar/   # Vista calendario (placeholder)
│   │   ├── task/       # Gestión de tareas (placeholder)
│   │   ├── timer/      # Contador pomodoro (placeholder)
│   │   ├── points/     # Sistema de puntos (placeholder)
│   │   └── settings/   # Configuración (placeholder)
│   └── theme/          # Temas, colores
└── util/               # Helpers, extensiones
```

## Para abrir en Android Studio
1. Abrir Android Studio
2. File > Open > Seleccionar la carpeta `atomic-timer-native`
3. Esperar a que Gradle sincronice
4. Run > Run 'app'

## Base de datos
- 5 entidades: Task, ScheduledTask, PomodoroSession, PointsTransaction, Reward
- 5 DAOs con queries completas
- Repository pattern implementado

## Siguiente paso: Fase 2
- CRUD de tareas
- Formulario crear/editar tarea
- Programación de tareas en calendario
