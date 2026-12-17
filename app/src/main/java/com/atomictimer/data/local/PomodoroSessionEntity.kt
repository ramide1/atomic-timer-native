package com.atomictimer.data.local

import androidx.room.Entity
import androidx.room.ForeignKey
import androidx.room.Index
import androidx.room.PrimaryKey

@Entity(
    tableName = "pomodoro_sessions",
    foreignKeys = [
        ForeignKey(
            entity = ScheduledTaskEntity::class,
            parentColumns = ["id"],
            childColumns = ["scheduledTaskId"],
            onDelete = ForeignKey.CASCADE
        )
    ],
    indices = [Index("scheduledTaskId")]
)
data class PomodoroSessionEntity(
    @PrimaryKey(autoGenerate = true)
    val id: Long = 0,
    val scheduledTaskId: Long,
    val workMinutesConfigured: Int,
    val breakMinutesConfigured: Int,
    val actualWorkMs: Long = 0,
    val actualBreakMs: Long = 0,
    val completedPomodoros: Int = 0,
    val isCompleted: Boolean = false,
    val startedAt: Long = System.currentTimeMillis(),
    val endedAt: Long? = null
)
