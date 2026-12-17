package com.atomictimer.domain.model

data class ScheduledTask(
    val id: Long = 0,
    val taskId: Long,
    val task: Task? = null,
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
) {
    val startTimeString: String
        get() = "%02d:%02d".format(startHour, startMinute)

    val endTimeString: String
        get() = "%02d:%02d".format(endHour, endMinute)

    val durationMinutes: Int
        get() {
            val startTotalMinutes = startHour * 60 + startMinute
            val endTotalMinutes = endHour * 60 + endMinute
            return endTotalMinutes - startTotalMinutes
        }
}
