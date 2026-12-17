package com.atomictimer.data.repository

import com.atomictimer.data.local.TaskDao
import com.atomictimer.data.local.TaskEntity
import com.atomictimer.domain.model.Task
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import javax.inject.Inject
import javax.inject.Singleton

@Singleton
class TaskRepository @Inject constructor(
    private val taskDao: TaskDao
) {
    fun getAllActiveTasks(): Flow<List<Task>> {
        return taskDao.getAllActiveTasks().map { entities ->
            entities.map { it.toDomain() }
        }
    }

    fun getAllTasks(): Flow<List<Task>> {
        return taskDao.getAllTasks().map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun getTaskById(taskId: Long): Task? {
        return taskDao.getTaskById(taskId)?.toDomain()
    }

    fun getTasksByCategory(category: String): Flow<List<Task>> {
        return taskDao.getTasksByCategory(category).map { entities ->
            entities.map { it.toDomain() }
        }
    }

    suspend fun insertTask(task: Task): Long {
        return taskDao.insertTask(task.toEntity())
    }

    suspend fun updateTask(task: Task) {
        taskDao.updateTask(task.toEntity())
    }

    suspend fun deleteTask(task: Task) {
        taskDao.deleteTask(task.toEntity())
    }

    suspend fun deactivateTask(taskId: Long) {
        taskDao.deactivateTask(taskId)
    }

    fun getActiveTaskCount(): Flow<Int> {
        return taskDao.getActiveTaskCount()
    }

    private fun TaskEntity.toDomain() = Task(
        id = id,
        name = name,
        description = description,
        category = category,
        colorHex = colorHex,
        emoji = emoji,
        pomodoroWorkMinutes = pomodoroWorkMinutes,
        pomodoroBreakMinutes = pomodoroBreakMinutes,
        basePoints = basePoints,
        difficulty = difficulty,
        isActive = isActive,
        createdAt = createdAt,
        updatedAt = updatedAt
    )

    private fun Task.toEntity() = TaskEntity(
        id = id,
        name = name,
        description = description,
        category = category,
        colorHex = colorHex,
        emoji = emoji,
        pomodoroWorkMinutes = pomodoroWorkMinutes,
        pomodoroBreakMinutes = pomodoroBreakMinutes,
        basePoints = basePoints,
        difficulty = difficulty,
        isActive = isActive,
        createdAt = createdAt,
        updatedAt = updatedAt
    )
}
