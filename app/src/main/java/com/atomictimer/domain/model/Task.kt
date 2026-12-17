package com.atomictimer.domain.model

data class Task(
    val id: Long = 0,
    val name: String,
    val description: String = "",
    val category: String = "",
    val colorHex: String = "#FF6D3A",
    val emoji: String = "",
    val pomodoroWorkMinutes: Int = 25,
    val pomodoroBreakMinutes: Int = 5,
    val basePoints: Int = 10,
    val difficulty: Float = 1.0f,
    val isActive: Boolean = true,
    val createdAt: Long = System.currentTimeMillis(),
    val updatedAt: Long = System.currentTimeMillis()
)
