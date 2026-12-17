package com.atomictimer.data.repository

import com.atomictimer.data.local.ScheduledTaskDao
import com.atomictimer.data.local.ScheduledTaskEntity
import com.atomictimer.domain.model.ScheduledTask
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class ScheduledTaskRepository @Inject constructor(
    private val scheduledTaskDao: ScheduledTaskDao
) {
    fun getScheduledTasksByDate(date: Long): Flow<List<ScheduledTask>> {
        return scheduledTaskDao.getScheduledTasksByDate(date).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getScheduledTasksBetweenDates(startDate: Long, endDate: Long): Flow<List<ScheduledTask>> {
        return scheduledTaskDao.getScheduledTasksBetweenDates(startDate, endDate).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getScheduledTasksByTaskId(taskId: Long): Flow<List<ScheduledTask>> {
        return scheduledTaskDao.getScheduledTasksByTaskId(taskId).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun getScheduledTaskById(scheduledTaskId: Long): ScheduledTask? {
        return scheduledTaskDao.getScheduledTaskById(scheduledTaskId)?.toDomain()
    }

    suspend fun getScheduledTaskAtTime(date: Long, hour: Int, minute: Int): ScheduledTask? {
        return scheduledTaskDao.getScheduledTaskAtTime(date, hour, minute)?.toDomain()
    }

    suspend fun insertScheduledTask(scheduledTask: ScheduledTask): Long {
        return scheduledTaskDao.insertScheduledTask(scheduledTask.toEntity())
    }

    suspend fun updateScheduledTask(scheduledTask: ScheduledTask) {
        scheduledTaskDao.updateScheduledTask(scheduledTask.toEntity())
    }

    suspend fun deleteScheduledTask(scheduledTask: ScheduledTask) {
        scheduledTaskDao.deleteScheduledTask(scheduledTask.toEntity())
    }

    suspend fun completeScheduledTask(scheduledTaskId: Long, actualStartMs: Long, actualEndMs: Long, pointsEarned: Int) {
        scheduledTaskDao.completeScheduledTask(scheduledTaskId, actualStartMs, actualEndMs, pointsEarned)
    }

    suspend fun skipScheduledTask(scheduledTaskId: Long) {
        scheduledTaskDao.skipScheduledTask(scheduledTaskId)
    }

    fun getCompletedCountForDate(date: Long): Flow<Int> {
        return scheduledTaskDao.getCompletedCountForDate(date)
    }

    fun getTotalCountForDate(date: Long): Flow<Int> {
        return scheduledTaskDao.getTotalCountForDate(date)
    }

    fun getTotalPointsForDate(date: Long): Flow<Int?> {
        return scheduledTaskDao.getTotalPointsForDate(date)
    }

    fun getTotalPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int?> {
        return scheduledTaskDao.getTotalPointsBetweenDates(startDate, endDate)
    }

    private fun ScheduledTaskEntity.toDomain() = ScheduledTask(
        id = id,
        taskId = taskId,
        scheduledDate = scheduledDate,
        startHour = startHour,
        startMinute = startMinute,
        endHour = endHour,
        endMinute = endMinute,
        isCompleted = isCompleted,
        isSkipped = isSkipped,
        actualStartMs = actualStartMs,
        actualEndMs = actualEndMs,
        pointsEarned = pointsEarned,
        createdAt = createdAt
    )

    private fun ScheduledTask.toEntity() = ScheduledTaskEntity(
        id = id,
        taskId = taskId,
        scheduledDate = scheduledDate,
        startHour = startHour,
        startMinute = startMinute,
        endHour = endHour,
        endMinute = endMinute,
        isCompleted = isCompleted,
        isSkipped = isSkipped,
        actualStartMs = actualStartMs,
        actualEndMs = actualEndMs,
        pointsEarned = pointsEarned,
        createdAt = createdAt
    )
}
