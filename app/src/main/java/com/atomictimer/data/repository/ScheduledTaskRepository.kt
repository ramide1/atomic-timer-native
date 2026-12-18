package com.atomictimer.data.repository

import com.atomictimer.data.CoreClient
import com.atomictimer.data.CoreEvents
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.util.DateUtils
import kotlinx.coroutines.flow.Flow
import javax.inject.Inject
import javax.inject.Singleton

/** Tareas programadas en el calendario. */
@Singleton
class ScheduledTaskRepository @Inject constructor() {

    fun getScheduledTasksByDate(date: Long): Flow<List<ScheduledTask>> =
        CoreEvents.observe { CoreClient.listScheduledByDate(DateUtils.getStartOfDay(date)) }

    fun getScheduledTasksBetweenDates(startDate: Long, endDate: Long): Flow<List<ScheduledTask>> =
        CoreEvents.observe {
            CoreClient.listScheduledBetween(
                DateUtils.getStartOfDay(startDate),
                DateUtils.getEndOfDay(endDate)
            )
        }

    suspend fun getScheduledTaskById(scheduledTaskId: Long): ScheduledTask? =
        CoreClient.getScheduled(scheduledTaskId)

    suspend fun insertScheduledTask(scheduledTask: ScheduledTask): Long {
        val normalized = scheduledTask.copy(
            scheduledDate = DateUtils.getStartOfDay(scheduledTask.scheduledDate)
        )
        val id = CoreClient.insertScheduled(normalized)
        CoreEvents.notifyChanged()
        return id
    }

    suspend fun deleteScheduledTask(scheduledTask: ScheduledTask) {
        CoreClient.deleteScheduled(scheduledTask.id)
        CoreEvents.notifyChanged()
    }

    suspend fun completeScheduledTask(
        scheduledTaskId: Long,
        actualStartMs: Long,
        actualEndMs: Long,
        pointsEarned: Int
    ) {
        CoreClient.completeScheduled(scheduledTaskId, actualStartMs, actualEndMs, pointsEarned)
        CoreEvents.notifyChanged()
    }

    suspend fun skipScheduledTask(scheduledTaskId: Long) {
        CoreClient.skipScheduled(scheduledTaskId)
        CoreEvents.notifyChanged()
    }
}
