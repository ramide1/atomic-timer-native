package com.atomictimer.ui.screens.task

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.R
import com.atomictimer.data.repository.ScheduledTaskRepository
import com.atomictimer.data.repository.TaskRepository
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.domain.model.Task
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import javax.inject.Inject

data class TaskFormUiState(
    val name: String = "",
    val description: String = "",
    val category: String = "",
    val colorHex: String = "#FF6D3A",
    val emoji: String = "",
    val pomodoroWorkMinutes: Int = 25,
    val pomodoroBreakMinutes: Int = 5,
    val basePoints: Int = 10,
    val difficulty: Float = 1.0f,
    val isEditing: Boolean = false,
    val isSaving: Boolean = false,
    val isSaved: Boolean = false,
    val error: Int? = null,
    val scheduleEnabled: Boolean = false,
    val scheduleDate: Long = System.currentTimeMillis(),
    val scheduleStartHour: Int = 9,
    val scheduleStartMinute: Int = 0,
    val scheduleEndHour: Int = 10,
    val scheduleEndMinute: Int = 0
) {
    val scheduleStartTime: String
        get() = "%02d:%02d".format(scheduleStartHour, scheduleStartMinute)

    val scheduleEndTime: String
        get() = "%02d:%02d".format(scheduleEndHour, scheduleEndMinute)

    val scheduleDurationMinutes: Int
        get() = (scheduleEndHour * 60 + scheduleEndMinute) - (scheduleStartHour * 60 + scheduleStartMinute)
}

@HiltViewModel
class TaskFormViewModel @Inject constructor(
    private val taskRepository: TaskRepository,
    private val scheduledTaskRepository: ScheduledTaskRepository
) : ViewModel() {

    private val _uiState = MutableStateFlow(TaskFormUiState())
    val uiState: StateFlow<TaskFormUiState> = _uiState.asStateFlow()

    private var editingTaskId: Long = 0

    fun loadTask(taskId: Long) {
        viewModelScope.launch {
            val task = taskRepository.getTaskById(taskId)
            if (task != null) {
                editingTaskId = task.id
                _uiState.value = TaskFormUiState(
                    name = task.name,
                    description = task.description,
                    category = task.category,
                    colorHex = task.colorHex,
                    emoji = task.emoji,
                    pomodoroWorkMinutes = task.pomodoroWorkMinutes,
                    pomodoroBreakMinutes = task.pomodoroBreakMinutes,
                    basePoints = task.basePoints,
                    difficulty = task.difficulty,
                    isEditing = true
                )
            }
        }
    }

    fun updateName(name: String) {
        _uiState.value = _uiState.value.copy(name = name, error = null)
    }

    fun updateDescription(description: String) {
        _uiState.value = _uiState.value.copy(description = description)
    }

    fun updateCategory(category: String) {
        _uiState.value = _uiState.value.copy(category = category)
    }

    fun updateColor(colorHex: String) {
        _uiState.value = _uiState.value.copy(colorHex = colorHex)
    }

    fun updateEmoji(emoji: String) {
        _uiState.value = _uiState.value.copy(emoji = emoji)
    }

    fun updateWorkMinutes(minutes: Int) {
        _uiState.value = _uiState.value.copy(pomodoroWorkMinutes = minutes.coerceIn(5, 120))
    }

    fun updateBreakMinutes(minutes: Int) {
        _uiState.value = _uiState.value.copy(pomodoroBreakMinutes = minutes.coerceIn(1, 30))
    }

    fun updateBasePoints(points: Int) {
        _uiState.value = _uiState.value.copy(basePoints = points.coerceIn(1, 100))
    }

    fun updateDifficulty(difficulty: Float) {
        _uiState.value = _uiState.value.copy(difficulty = difficulty.coerceIn(0.5f, 3.0f))
    }

    fun toggleSchedule() {
        _uiState.value = _uiState.value.copy(scheduleEnabled = !_uiState.value.scheduleEnabled)
    }

    fun updateScheduleDate(date: Long) {
        _uiState.value = _uiState.value.copy(scheduleDate = date)
    }

    fun updateScheduleStartTime(hour: Int, minute: Int) {
        _uiState.value = _uiState.value.copy(
            scheduleStartHour = hour,
            scheduleStartMinute = minute
        )
    }

    fun updateScheduleEndTime(hour: Int, minute: Int) {
        _uiState.value = _uiState.value.copy(
            scheduleEndHour = hour,
            scheduleEndMinute = minute
        )
    }

    fun saveTask() {
        val state = _uiState.value
        if (state.name.isBlank()) {
            _uiState.value = state.copy(error = R.string.tasks_name_required)
            return
        }

        if (state.scheduleEnabled && state.scheduleDurationMinutes <= 0) {
            _uiState.value = state.copy(error = R.string.tasks_end_after_start_error)
            return
        }

        _uiState.value = state.copy(isSaving = true)

        viewModelScope.launch {
            val task = Task(
                id = if (state.isEditing) editingTaskId else 0,
                name = state.name.trim(),
                description = state.description.trim(),
                category = state.category.trim(),
                colorHex = state.colorHex,
                emoji = state.emoji,
                pomodoroWorkMinutes = state.pomodoroWorkMinutes,
                pomodoroBreakMinutes = state.pomodoroBreakMinutes,
                basePoints = state.basePoints,
                difficulty = state.difficulty
            )

            val taskId = if (state.isEditing) {
                taskRepository.updateTask(task)
                task.id
            } else {
                taskRepository.insertTask(task)
            }

            if (state.scheduleEnabled) {
                val scheduledTask = ScheduledTask(
                    taskId = taskId,
                    scheduledDate = state.scheduleDate,
                    startHour = state.scheduleStartHour,
                    startMinute = state.scheduleStartMinute,
                    endHour = state.scheduleEndHour,
                    endMinute = state.scheduleEndMinute
                )
                scheduledTaskRepository.insertScheduledTask(scheduledTask)
            }

            _uiState.value = _uiState.value.copy(isSaving = false, isSaved = true)
        }
    }

    fun resetSaved() {
        _uiState.value = _uiState.value.copy(isSaved = false)
    }
}
