package com.atomictimer.ui.screens.calendar

import android.content.Context
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.data.repository.ScheduledTaskRepository
import com.atomictimer.data.repository.TaskRepository
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.domain.model.Task
import com.atomictimer.util.SoundHelper
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import java.util.Calendar
import javax.inject.Inject

data class CalendarUiState(
    val currentMonth: Int = Calendar.getInstance().get(Calendar.MONTH),
    val currentYear: Int = Calendar.getInstance().get(Calendar.YEAR),
    val selectedDate: Long = System.currentTimeMillis(),
    val scheduledTasks: Map<Long, List<ScheduledTask>> = emptyMap(),
    val selectedDateTasks: List<ScheduledTask> = emptyList(),
    val availableTasks: List<Task> = emptyList(),
    val isLoading: Boolean = true,
    val showTaskSelectorDialog: Boolean = false,
    val showScheduleDialog: Boolean = false,
    val taskToSchedule: Task? = null
)

@HiltViewModel
class CalendarViewModel @Inject constructor(
    @ApplicationContext private val context: Context,
    private val scheduledTaskRepository: ScheduledTaskRepository,
    private val taskRepository: TaskRepository
) : ViewModel() {

    private val _uiState = MutableStateFlow(CalendarUiState())
    val uiState: StateFlow<CalendarUiState> = _uiState.asStateFlow()

    init {
        loadData()
    }

    private fun loadData() {
        viewModelScope.launch {
            taskRepository.getAllActiveTasks().collect { tasks ->
                _uiState.value = _uiState.value.copy(availableTasks = tasks)
            }
        }

        loadMonth(_uiState.value.currentYear, _uiState.value.currentMonth)
        loadSelectedDateTasks(_uiState.value.selectedDate)
    }

    private fun loadMonth(year: Int, month: Int) {
        viewModelScope.launch {
            val calendar = Calendar.getInstance().apply {
                set(year, month, 1)
                set(Calendar.DAY_OF_MONTH, 1)
                set(Calendar.HOUR_OF_DAY, 0)
                set(Calendar.MINUTE, 0)
                set(Calendar.SECOND, 0)
                set(Calendar.MILLISECOND, 0)
            }
            val startDate = calendar.timeInMillis

            calendar.add(Calendar.MONTH, 1)
            val endDate = calendar.timeInMillis

            scheduledTaskRepository.getScheduledTasksBetweenDates(startDate, endDate).collect { tasks ->
                val grouped = tasks.groupBy { it.scheduledDate }
                _uiState.value = _uiState.value.copy(
                    scheduledTasks = grouped,
                    isLoading = false
                )
            }
        }
    }

    private fun loadSelectedDateTasks(date: Long) {
        viewModelScope.launch {
            scheduledTaskRepository.getScheduledTasksByDate(date).collect { tasks ->
                _uiState.value = _uiState.value.copy(selectedDateTasks = tasks)
            }
        }
    }

    fun selectDate(date: Long) {
        _uiState.value = _uiState.value.copy(selectedDate = date)
        loadSelectedDateTasks(date)
    }

    fun previousMonth() {
        val calendar = Calendar.getInstance().apply {
            set(Calendar.YEAR, _uiState.value.currentYear)
            set(Calendar.MONTH, _uiState.value.currentMonth)
            add(Calendar.MONTH, -1)
        }
        val newMonth = calendar.get(Calendar.MONTH)
        val newYear = calendar.get(Calendar.YEAR)
        _uiState.value = _uiState.value.copy(
            currentMonth = newMonth,
            currentYear = newYear
        )
        loadMonth(newYear, newMonth)
    }

    fun nextMonth() {
        val calendar = Calendar.getInstance().apply {
            set(Calendar.YEAR, _uiState.value.currentYear)
            set(Calendar.MONTH, _uiState.value.currentMonth)
            add(Calendar.MONTH, 1)
        }
        val newMonth = calendar.get(Calendar.MONTH)
        val newYear = calendar.get(Calendar.YEAR)
        _uiState.value = _uiState.value.copy(
            currentMonth = newMonth,
            currentYear = newYear
        )
        loadMonth(newYear, newMonth)
    }

    fun showTaskSelector() {
        _uiState.value = _uiState.value.copy(showTaskSelectorDialog = true)
    }

    fun hideTaskSelector() {
        _uiState.value = _uiState.value.copy(showTaskSelectorDialog = false)
    }

    fun selectTaskToSchedule(task: Task) {
        _uiState.value = _uiState.value.copy(
            showTaskSelectorDialog = false,
            showScheduleDialog = true,
            taskToSchedule = task
        )
    }

    fun showScheduleDialog(task: Task) {
        _uiState.value = _uiState.value.copy(
            showScheduleDialog = true,
            taskToSchedule = task
        )
    }

    fun hideScheduleDialog() {
        _uiState.value = _uiState.value.copy(
            showScheduleDialog = false,
            taskToSchedule = null
        )
    }

    fun scheduleTask(startHour: Int, startMinute: Int, endHour: Int, endMinute: Int) {
        val task = _uiState.value.taskToSchedule ?: return
        val selectedDate = _uiState.value.selectedDate

        viewModelScope.launch {
            val scheduledTask = ScheduledTask(
                taskId = task.id,
                scheduledDate = selectedDate,
                startHour = startHour,
                startMinute = startMinute,
                endHour = endHour,
                endMinute = endMinute
            )
            scheduledTaskRepository.insertScheduledTask(scheduledTask)
            hideScheduleDialog()
        }
    }

    fun deleteScheduledTask(scheduledTask: ScheduledTask) {
        viewModelScope.launch {
            scheduledTaskRepository.deleteScheduledTask(scheduledTask)
        }
    }

    fun completeScheduledTask(scheduledTask: ScheduledTask) {
        SoundHelper.playBeep(context)
        viewModelScope.launch {
            val durationMs = scheduledTask.durationMinutes * 60 * 1000L
            val points = (scheduledTask.durationMinutes * 1.5).toInt()
            scheduledTaskRepository.completeScheduledTask(
                scheduledTaskId = scheduledTask.id,
                actualStartMs = scheduledTask.actualStartMs ?: System.currentTimeMillis(),
                actualEndMs = System.currentTimeMillis(),
                pointsEarned = points
            )
        }
    }

    fun skipScheduledTask(scheduledTask: ScheduledTask) {
        viewModelScope.launch {
            scheduledTaskRepository.skipScheduledTask(scheduledTask.id)
        }
    }
}
