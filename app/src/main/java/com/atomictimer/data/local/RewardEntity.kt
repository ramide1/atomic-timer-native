package com.atomictimer.data.local

import androidx.room.Entity
import androidx.room.PrimaryKey

@Entity(tableName = "rewards")
data class RewardEntity(
    @PrimaryKey(autoGenerate = true)
    val id: Long = 0,
    val name: String,
    val description: String,
    val category: String,
    val costPoints: Int,
    val iconEmoji: String = "",
    val isUnlocked: Boolean = false,
    val purchasedAt: Long? = null,
    val createdAt: Long = System.currentTimeMillis()
)
