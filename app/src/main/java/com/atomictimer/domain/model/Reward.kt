package com.atomictimer.domain.model

data class Reward(
    val id: Long = 0,
    val name: String,
    val description: String,
    val category: RewardCategory,
    val costPoints: Int,
    val iconEmoji: String = "",
    val isUnlocked: Boolean = false,
    val purchasedAt: Long? = null,
    val createdAt: Long = System.currentTimeMillis()
)

enum class RewardCategory(val displayName: String) {
    TIME("Tiempo"),
    AESTHETIC("Estética"),
    FUNCTIONAL("Funcional"),
    ACHIEVEMENT("Logro")
}
