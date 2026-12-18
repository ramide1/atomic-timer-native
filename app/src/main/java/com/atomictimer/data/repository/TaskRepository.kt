package com.atomictimer.data.repository

import com.atomictimer.data.CoreClient
import com.atomictimer.data.CoreEvents
import com.atomictimer.domain.model.Task
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.withContext
import javax.inject.Inject
import javax.inject.Singleton

/** Tareas: la lógica y la persistencia viven en el core Rust. */
@Singleton
class TaskRepository @Inject constructor() {

    fun getAllActiveTasks(): Flow<List<Task>> = CoreEvents.observe { CoreClient.listActiveTasks() }

    suspend fun getTaskById(taskId: Long): Task? = withContext(Dispatchers.IO) {
        CoreClient.getTask(taskId)
    }

    suspend fun insertTask(task: Task): Long {
        val id = withContext(Dispatchers.IO) { CoreClient.insertTask(task) }
        CoreEvents.notifyChanged()
        return id
    }

    suspend fun updateTask(task: Task) {
        withContext(Dispatchers.IO) { CoreClient.updateTask(task) }
        CoreEvents.notifyChanged()
    }

    suspend fun deactivateTask(taskId: Long) {
        withContext(Dispatchers.IO) { CoreClient.deactivateTask(taskId) }
        CoreEvents.notifyChanged()
    }
}
