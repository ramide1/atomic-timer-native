package com.atomictimer.domain.model

data class DailyStats(
    val date: Long,
    val totalScheduled: Int = 0,
    val completed: Int = 0,
    val skipped: Int = 0,
    val pointsEarned: Int = 0,
    val totalWorkMs: Long = 0,
    val completedPomodoros: Int = 0
) {
    val completionRate: Float
        get() = if (totalScheduled > 0) completed.toFloat() / totalScheduled else 0f

    val totalWorkHours: Float
        get() = totalWorkMs / 3600000f
}
