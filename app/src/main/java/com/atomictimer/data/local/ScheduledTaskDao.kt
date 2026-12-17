package com.atomictimer.data.local

import androidx.room.Dao
import androidx.room.Delete
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import androidx.room.Update
import kotlinx.coroutines.flow.Flow

@Dao
interface ScheduledTaskDao {
    @Query("SELECT * FROM scheduled_tasks WHERE scheduledDate = :date ORDER BY startHour, startMinute")
    fun getScheduledTasksByDate(date: Long): Flow<List<ScheduledTaskEntity>>

    @Query("SELECT * FROM scheduled_tasks WHERE scheduledDate BETWEEN :startDate AND :endDate ORDER BY scheduledDate, startHour, startMinute")
    fun getScheduledTasksBetweenDates(startDate: Long, endDate: Long): Flow<List<ScheduledTaskEntity>>

    @Query("SELECT * FROM scheduled_tasks WHERE taskId = :taskId ORDER BY scheduledDate DESC")
    fun getScheduledTasksByTaskId(taskId: Long): Flow<List<ScheduledTaskEntity>>

    @Query("SELECT * FROM scheduled_tasks WHERE id = :scheduledTaskId")
    suspend fun getScheduledTaskById(scheduledTaskId: Long): ScheduledTaskEntity?

    @Query("SELECT * FROM scheduled_tasks WHERE scheduledDate = :date AND startHour = :hour AND startMinute = :minute")
    suspend fun getScheduledTaskAtTime(date: Long, hour: Int, minute: Int): ScheduledTaskEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertScheduledTask(scheduledTask: ScheduledTaskEntity): Long

    @Update
    suspend fun updateScheduledTask(scheduledTask: ScheduledTaskEntity)

    @Delete
    suspend fun deleteScheduledTask(scheduledTask: ScheduledTaskEntity)

    @Query("UPDATE scheduled_tasks SET isCompleted = 1, actualStartMs = :actualStartMs, actualEndMs = :actualEndMs, pointsEarned = :pointsEarned WHERE id = :scheduledTaskId")
    suspend fun completeScheduledTask(scheduledTaskId: Long, actualStartMs: Long, actualEndMs: Long, pointsEarned: Int)

    @Query("UPDATE scheduled_tasks SET isSkipped = 1 WHERE id = :scheduledTaskId")
    suspend fun skipScheduledTask(scheduledTaskId: Long)

    @Query("SELECT COUNT(*) FROM scheduled_tasks WHERE scheduledDate = :date AND isCompleted = 1")
    fun getCompletedCountForDate(date: Long): Flow<Int>

    @Query("SELECT COUNT(*) FROM scheduled_tasks WHERE scheduledDate = :date")
    fun getTotalCountForDate(date: Long): Flow<Int>

    @Query("SELECT SUM(pointsEarned) FROM scheduled_tasks WHERE scheduledDate = :date")
    fun getTotalPointsForDate(date: Long): Flow<Int?>

    @Query("SELECT SUM(pointsEarned) FROM scheduled_tasks WHERE scheduledDate BETWEEN :startDate AND :endDate")
    fun getTotalPointsBetweenDates(startDate: Long, endDate: Long): Flow<Int?>
}
