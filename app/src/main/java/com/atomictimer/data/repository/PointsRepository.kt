package com.atomictimer.data.repository

import com.atomictimer.data.CoreClient
import com.atomictimer.data.CoreEvents
import com.atomictimer.domain.model.PointsTransaction
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.withContext
import javax.inject.Inject
import javax.inject.Singleton

/** Libro de puntos: cada movimiento se registra en el core Rust. */
@Singleton
class PointsRepository @Inject constructor() {

    fun getAllTransactions(): Flow<List<PointsTransaction>> =
        CoreEvents.observe { CoreClient.listPointsTransactions() }

    suspend fun insertTransaction(transaction: PointsTransaction): Long {
        val id = withContext(Dispatchers.IO) { CoreClient.insertPointsTransaction(transaction) }
        CoreEvents.notifyChanged()
        return id
    }

    fun getTotalPoints(): Flow<Int> = CoreEvents.observe { CoreClient.totalPoints().toInt() }
}
