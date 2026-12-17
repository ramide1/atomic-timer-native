package com.atomictimer.data.local

import androidx.room.Entity
import androidx.room.PrimaryKey

@Entity(tableName = "points_transactions")
data class PointsTransactionEntity(
    @PrimaryKey(autoGenerate = true)
    val id: Long = 0,
    val amount: Int,
    val type: String,
    val description: String,
    val relatedTaskId: Long? = null,
    val relatedScheduledTaskId: Long? = null,
    val createdAt: Long = System.currentTimeMillis()
)
