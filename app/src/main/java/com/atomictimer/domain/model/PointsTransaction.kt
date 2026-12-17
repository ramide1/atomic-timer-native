package com.atomictimer.domain.model

data class PointsTransaction(
    val id: Long = 0,
    val amount: Int,
    val type: TransactionType,
    val description: String,
    val relatedTaskId: Long? = null,
    val relatedScheduledTaskId: Long? = null,
    val createdAt: Long = System.currentTimeMillis()
)

enum class TransactionType {
    EARNED,
    SPENT,
    BONUS,
    PENALTY
}
