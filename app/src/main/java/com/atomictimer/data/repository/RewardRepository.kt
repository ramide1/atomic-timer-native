package com.atomictimer.data.repository

import com.atomictimer.data.local.RewardDao
import com.atomictimer.data.local.RewardEntity
import com.atomictimer.domain.model.Reward
import com.atomictimer.domain.model.RewardCategory
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class RewardRepository @Inject constructor(
    private val rewardDao: RewardDao
) {
    fun getAllRewards(): Flow<List<Reward>> {
        return rewardDao.getAllRewards().map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getRewardsByCategory(category: RewardCategory): Flow<List<Reward>> {
        return rewardDao.getRewardsByCategory(category.name).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getUnlockedRewards(): Flow<List<Reward>> {
        return rewardDao.getUnlockedRewards().map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun getRewardById(rewardId: Long): Reward? {
        return rewardDao.getRewardById(rewardId)?.toDomain()
    }

    suspend fun insertReward(reward: Reward): Long {
        return rewardDao.insertReward(reward.toEntity())
    }

    suspend fun updateReward(reward: Reward) {
        rewardDao.updateReward(reward.toEntity())
    }

    suspend fun deleteReward(reward: Reward) {
        rewardDao.deleteReward(reward.toEntity())
    }

    suspend fun unlockReward(rewardId: Long) {
        rewardDao.unlockReward(rewardId)
    }

    private fun RewardEntity.toDomain() = Reward(
        id = id,
        name = name,
        description = description,
        category = RewardCategory.valueOf(category),
        costPoints = costPoints,
        iconEmoji = iconEmoji,
        isUnlocked = isUnlocked,
        purchasedAt = purchasedAt,
        createdAt = createdAt
    )

    private fun Reward.toEntity() = RewardEntity(
        id = id,
        name = name,
        description = description,
        category = category.name,
        costPoints = costPoints,
        iconEmoji = iconEmoji,
        isUnlocked = isUnlocked,
        purchasedAt = purchasedAt,
        createdAt = createdAt
    )
}
