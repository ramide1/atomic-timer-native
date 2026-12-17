package com.atomictimer.domain.model

data class PomodoroSession(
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
) {
    val actualWorkMinutes: Int
        get() = (actualWorkMs / 60000).toInt()

    val actualBreakMinutes: Int
        get() = (actualBreakMs / 60000).toInt()
}
