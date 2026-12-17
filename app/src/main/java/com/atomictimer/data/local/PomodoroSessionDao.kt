package com.atomictimer.data.local

import androidx.room.Dao
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import androidx.room.Update
import kotlinx.coroutines.flow.Flow

@Dao
interface PomodoroSessionDao {
    @Query("SELECT * FROM pomodoro_sessions WHERE scheduledTaskId = :scheduledTaskId")
    fun getSessionsByScheduledTask(scheduledTaskId: Long): Flow<List<PomodoroSessionEntity>>

    @Query("SELECT * FROM pomodoro_sessions WHERE id = :sessionId")
    suspend fun getSessionById(sessionId: Long): PomodoroSessionEntity?

    @Query("SELECT * FROM pomodoro_sessions WHERE isCompleted = 0 ORDER BY startedAt DESC LIMIT 1")
    fun getActiveSession(): Flow<PomodoroSessionEntity?>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertSession(session: PomodoroSessionEntity): Long

    @Update
    suspend fun updateSession(session: PomodoroSessionEntity)

    @Query("UPDATE pomodoro_sessions SET actualWorkMs = :actualWorkMs, actualBreakMs = :actualBreakMs, completedPomodoros = :completedPomodoros WHERE id = :sessionId")
    suspend fun updateSessionProgress(sessionId: Long, actualWorkMs: Long, actualBreakMs: Long, completedPomodoros: Int)

    @Query("UPDATE pomodoro_sessions SET isCompleted = 1, endedAt = :endedAt WHERE id = :sessionId")
    suspend fun completeSession(sessionId: Long, endedAt: Long = System.currentTimeMillis())

    @Query("SELECT SUM(actualWorkMs) FROM pomodoro_sessions WHERE isCompleted = 1 AND startedAt BETWEEN :startDate AND :endDate")
    fun getTotalWorkMsBetweenDates(startDate: Long, endDate: Long): Flow<Long?>

    @Query("SELECT SUM(completedPomodoros) FROM pomodoro_sessions WHERE isCompleted = 1 AND startedAt BETWEEN :startDate AND :endDate")
    fun getTotalPomodorosBetweenDates(startDate: Long, endDate: Long): Flow<Int?>
}
