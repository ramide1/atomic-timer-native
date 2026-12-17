package com.atomictimer.data.local

import androidx.room.Dao
import androidx.room.Delete
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import androidx.room.Update
import kotlinx.coroutines.flow.Flow

@Dao
interface RewardDao {
    @Query("SELECT * FROM rewards ORDER BY costPoints ASC")
    fun getAllRewards(): Flow<List<RewardEntity>>

    @Query("SELECT * FROM rewards WHERE category = :category ORDER BY costPoints ASC")
    fun getRewardsByCategory(category: String): Flow<List<RewardEntity>>

    @Query("SELECT * FROM rewards WHERE isUnlocked = 1")
    fun getUnlockedRewards(): Flow<List<RewardEntity>>

    @Query("SELECT * FROM rewards WHERE id = :rewardId")
    suspend fun getRewardById(rewardId: Long): RewardEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertReward(reward: RewardEntity): Long

    @Update
    suspend fun updateReward(reward: RewardEntity)

    @Delete
    suspend fun deleteReward(reward: RewardEntity)

    @Query("UPDATE rewards SET isUnlocked = 1, purchasedAt = :purchasedAt WHERE id = :rewardId")
    suspend fun unlockReward(rewardId: Long, purchasedAt: Long = System.currentTimeMillis())
}
