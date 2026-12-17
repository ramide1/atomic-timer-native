package com.atomictimer.data.repository

import com.atomictimer.data.local.PointsTransactionDao
import com.atomictimer.data.local.PointsTransactionEntity
import com.atomictimer.domain.model.PointsTransaction
import com.atomictimer.domain.model.TransactionType
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class PointsRepository @Inject constructor(
    private val pointsTransactionDao: PointsTransactionDao
) {
    fun getAllTransactions(): Flow<List<PointsTransaction>> {
        return pointsTransactionDao.getAllTransactions().map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getTransactionsByType(type: TransactionType): Flow<List<PointsTransaction>> {
        return pointsTransactionDao.getTransactionsByType(type.name.lowercase()).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getTransactionsBetweenDates(startDate: Long, endDate: Long): Flow<List<PointsTransaction>> {
        return pointsTransactionDao.getTransactionsBetweenDates(startDate, endDate).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun insertTransaction(transaction: PointsTransaction): Long {
        return pointsTransactionDao.insertTransaction(transaction.toEntity())
    }

    fun getTotalPoints(): Flow<Int> {
        return pointsTransactionDao.getTotalPoints()
    }

    fun getTotalPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int> {
        return pointsTransactionDao.getTotalPointsBetweenDates(startDate, endDate)
    }

    fun getEarnedPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int> {
        return pointsTransactionDao.getEarnedPointsBetweenDates(startDate, endDate)
    }

    fun getSpentPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int> {
        return pointsTransactionDao.getSpentPointsBetweenDates(startDate, endDate)
    }

    private fun PointsTransactionEntity.toDomain() = PointsTransaction(
        id = id,
        amount = amount,
        type = TransactionType.valueOf(type.uppercase()),
        description = description,
        relatedTaskId = relatedTaskId,
        relatedScheduledTaskId = relatedScheduledTaskId,
        createdAt = createdAt
    )

    private fun PointsTransaction.toEntity() = PointsTransactionEntity(
        id = id,
        amount = amount,
        type = type.name.lowercase(),
        description = description,
        relatedTaskId = relatedTaskId,
        relatedScheduledTaskId = relatedScheduledTaskId,
        createdAt = createdAt
    )
}
