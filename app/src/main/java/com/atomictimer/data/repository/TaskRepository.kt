package com.atomictimer.data.repository

import com.atomictimer.data.CoreClient
import com.atomictimer.data.CoreEvents
import com.atomictimer.domain.model.Task
import kotlinx.coroutines.flow.Flow
import javax.inject.Inject
import javax.inject.Singleton

/** Tareas: la lógica y la persistencia viven en el core Rust. */
@Singleton
class TaskRepository @Inject constructor() {

    fun getAllActiveTasks(): Flow<List<Task>> = CoreEvents.observe { CoreClient.listActiveTasks() }

    suspend fun getTaskById(taskId: Long): Task? = CoreClient.getTask(taskId)

    suspend fun insertTask(task: Task): Long {
        val id = CoreClient.insertTask(task)
        CoreEvents.notifyChanged()
        return id
    }

    suspend fun updateTask(task: Task) {
        CoreClient.updateTask(task)
        CoreEvents.notifyChanged()
    }

    suspend fun deactivateTask(taskId: Long) {
        CoreClient.deactivateTask(taskId)
        CoreEvents.notifyChanged()
    }
}
