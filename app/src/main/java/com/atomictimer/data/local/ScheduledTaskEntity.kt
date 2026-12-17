package com.atomictimer.data.local

import androidx.room.Entity
import androidx.room.ForeignKey
import androidx.room.Index
import androidx.room.PrimaryKey

@Entity(
    tableName = "scheduled_tasks",
    foreignKeys = [
        ForeignKey(
            entity = TaskEntity::class,
            parentColumns = ["id"],
            childColumns = ["taskId"],
            onDelete = ForeignKey.CASCADE
        )
    ],
    indices = [Index("taskId"), Index("scheduledDate")]
)
data class ScheduledTaskEntity(
    @PrimaryKey(autoGenerate = true)
    val id: Long = 0,
    val taskId: Long,
    val scheduledDate: Long,
    val startHour: Int,
    val startMinute: Int,
    val endHour: Int,
    val endMinute: Int,
    val isCompleted: Boolean = false,
    val isSkipped: Boolean = false,
    val actualStartMs: Long? = null,
    val actualEndMs: Long? = null,
    val pointsEarned: Int = 0,
    val createdAt: Long = System.currentTimeMillis()
)
