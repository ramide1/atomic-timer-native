package com.atomictimer.data.local

import androidx.room.Dao
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import kotlinx.coroutines.flow.Flow

@Dao
interface PointsTransactionDao {
    @Query("SELECT * FROM points_transactions ORDER BY createdAt DESC")
    fun getAllTransactions(): Flow<List<PointsTransactionEntity>>

    @Query("SELECT * FROM points_transactions WHERE type = :type ORDER BY createdAt DESC")
    fun getTransactionsByType(type: String): Flow<List<PointsTransactionEntity>>

    @Query("SELECT * FROM points_transactions WHERE createdAt BETWEEN :startDate AND :endDate ORDER BY createdAt DESC")
    fun getTransactionsBetweenDates(startDate: Long, endDate: Long): Flow<List<PointsTransactionEntity>>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertTransaction(transaction: PointsTransactionEntity): Long

    @Query("SELECT COALESCE(SUM(amount), 0) FROM points_transactions")
    fun getTotalPoints(): Flow<Int>

    @Query("SELECT COALESCE(SUM(amount), 0) FROM points_transactions WHERE createdAt BETWEEN :startDate AND :endDate")
    fun getTotalPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int>

    @Query("SELECT COALESCE(SUM(amount), 0) FROM points_transactions WHERE type = 'earned' AND createdAt BETWEEN :startDate AND :endDate")
    fun getEarnedPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int>

    @Query("SELECT COALESCE(SUM(amount), 0) FROM points_transactions WHERE type = 'spent' AND createdAt BETWEEN :startDate AND :endDate")
    fun getSpentPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int>
}
