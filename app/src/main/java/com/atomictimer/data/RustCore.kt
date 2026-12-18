package com.atomictimer.data

/**
 * Declaraciones JNI. Todo el estado (SQLite, timer, puntos) vive en el core
 * Rust (`libatomictimer_android.so`); acá solo se cruza la frontera.
 */
object RustCore {
    init {
        System.loadLibrary("atomictimer_android")
    }

    /** Abre la base una vez por proceso. Devuelve false si falló. */
    external fun initialize(dbPath: String): Boolean

    /**
     * Dispatcher único: `method` + argumentos JSON.
     * Devuelve `{"ok":true,"data":...}` o `{"ok":false,"error":"..."}`.
     */
    external fun call(method: String, args: String): String
}
