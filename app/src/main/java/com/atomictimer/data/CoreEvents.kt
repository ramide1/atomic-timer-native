package com.atomictimer.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map

/**
 * Señal de cambios del core. Los repositorios la observan para re-emitir sus
 * `Flow` después de cada escritura, reemplazando la reactividad que daba Room.
 */
object CoreEvents {
    private val _changes = MutableSharedFlow<Unit>(extraBufferCapacity = 8)
    val changes: SharedFlow<Unit> = _changes

    fun notifyChanged() {
        _changes.tryEmit(Unit)
    }

    /**
     * Emite una carga inicial y una nueva carga por cada cambio.
     *
     * Las lecturas van al core por JNI y consultan SQLite: se ejecutan en IO
     * para no bloquear el hilo principal.
     */
    fun <T> observe(load: () -> T): Flow<T> = flow {
        emit(load())
        emitAll(changes.map { load() })
    }.flowOn(Dispatchers.IO)
}
