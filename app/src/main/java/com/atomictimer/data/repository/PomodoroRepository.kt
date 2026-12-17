package com.atomictimer.data.repository

import com.atomictimer.data.local.PomodoroSessionDao
import com.atomictimer.data.local.PomodoroSessionEntity
import com.atomictimer.domain.model.PomodoroSession
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class PomodoroRepository @Inject constructor(
    private val pomodoroSessionDao: PomodoroSessionDao
) {
    fun getSessionsByScheduledTask(scheduledTaskId: Long): Flow<List<PomodoroSession>> {
        return pomodoroSessionDao.getSessionsByScheduledTask(scheduledTaskId).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun getSessionById(sessionId: Long): PomodoroSession? {
        return pomodoroSessionDao.getSessionById(sessionId)?.toDomain()
    }

    fun getActiveSession(): Flow<PomodoroSession?> {
        return pomodoroSessionDao.getActiveSession().map { it?.toDomain() }
    }

    suspend fun insertSession(session: PomodoroSession): Long {
        return pomodoroSessionDao.insertSession(session.toEntity())
    }

    suspend fun updateSession(session: PomodoroSession) {
        pomodoroSessionDao.updateSession(session.toEntity())
    }

    suspend fun updateSessionProgress(sessionId: Long, actualWorkMs: Long, actualBreakMs: Long, completedPomodoros: Int) {
        pomodoroSessionDao.updateSessionProgress(sessionId, actualWorkMs, actualBreakMs, completedPomodoros)
    }

    suspend fun completeSession(sessionId: Long) {
        pomodoroSessionDao.completeSession(sessionId)
    }

    fun getTotalWorkMsBetweenDates(startDate: Long, endDate: Long): Flow<Long?> {
        return pomodoroSessionDao.getTotalWorkMsBetweenDates(startDate, endDate)
    }

    fun getTotalPomodorosBetweenDates(startDate: Long, endDate: Long): Flow<Int?> {
        return pomodoroSessionDao.getTotalPomodorosBetweenDates(startDate, endDate)
    }

    private fun PomodoroSessionEntity.toDomain() = PomodoroSession(
        id = id,
        scheduledTaskId = scheduledTaskId,
        workMinutesConfigured = workMinutesConfigured,
        breakMinutesConfigured = breakMinutesConfigured,
        actualWorkMs = actualWorkMs,
        actualBreakMs = actualBreakMs,
        completedPomodoros = completedPomodoros,
        isCompleted = isCompleted,
        startedAt = startedAt,
        endedAt = endedAt
    )

    private fun PomodoroSession.toEntity() = PomodoroSessionEntity(
        id = id,
        scheduledTaskId = scheduledTaskId,
        workMinutesConfigured = workMinutesConfigured,
        breakMinutesConfigured = breakMinutesConfigured,
        actualWorkMs = actualWorkMs,
        actualBreakMs = actualBreakMs,
        completedPomodoros = completedPomodoros,
        isCompleted = isCompleted,
        startedAt = startedAt,
        endedAt = endedAt
    )
}
