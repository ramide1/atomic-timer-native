package com.atomictimer.ui.screens.timer

import android.content.Context
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.data.repository.PomodoroRepository
import com.atomictimer.data.repository.PointsRepository
import com.atomictimer.data.repository.ScheduledTaskRepository
import com.atomictimer.domain.model.PointsTransaction
import com.atomictimer.domain.model.PomodoroSession
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.domain.model.TransactionType
import com.atomictimer.util.SoundHelper
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import javax.inject.Inject

enum class TimerState {
    IDLE,
    WORKING,
    BREAK,
    PAUSED,
    COMPLETED
}

data class TimerUiState(
    val scheduledTask: ScheduledTask? = null,
    val taskName: String = "",
    val workMinutes: Int = 25,
    val breakMinutes: Int = 5,
    val timeRemainingMs: Long = 0,
    val totalTimeMs: Long = 0,
    val timerState: TimerState = TimerState.IDLE,
    val completedPomodoros: Int = 0,
    val totalWorkMs: Long = 0,
    val pointsEarned: Int = 0,
    val isLoading: Boolean = true,
    val isCompleted: Boolean = false
) {
    val progress: Float
        get() = if (totalTimeMs > 0) 1f - (timeRemainingMs.toFloat() / totalTimeMs) else 0f

    val minutesRemaining: Int
        get() = (timeRemainingMs / 1000 / 60).toInt()

    val secondsRemaining: Int
        get() = (timeRemainingMs / 1000 % 60).toInt()

    val timeDisplay: String
        get() = "%02d:%02d".format(minutesRemaining, secondsRemaining)
}

@HiltViewModel
class TimerViewModel @Inject constructor(
    savedStateHandle: SavedStateHandle,
    @ApplicationContext private val context: Context,
    private val scheduledTaskRepository: ScheduledTaskRepository,
    private val pomodoroRepository: PomodoroRepository,
    private val pointsRepository: PointsRepository
) : ViewModel() {

    private val scheduledTaskId: Long = savedStateHandle.get<Long>("scheduledTaskId") ?: 0L

    private val _uiState = MutableStateFlow(TimerUiState())
    val uiState: StateFlow<TimerUiState> = _uiState.asStateFlow()

    private var timerJob: Job? = null
    private var pomodoroSession: PomodoroSession? = null

    init {
        loadScheduledTask()
    }

    private fun loadScheduledTask() {
        viewModelScope.launch {
            val scheduledTask = scheduledTaskRepository.getScheduledTaskById(scheduledTaskId)
            if (scheduledTask != null) {
                val task = scheduledTaskRepository.getScheduledTaskById(scheduledTaskId)
                _uiState.value = _uiState.value.copy(
                    scheduledTask = scheduledTask,
                    taskName = "Tarea programada",
                    workMinutes = scheduledTask.durationMinutes.coerceIn(5, 120),
                    breakMinutes = 5,
                    isLoading = false,
                    timeRemainingMs = scheduledTask.durationMinutes * 60 * 1000L,
                    totalTimeMs = scheduledTask.durationMinutes * 60 * 1000L
                )
            } else {
                _uiState.value = _uiState.value.copy(isLoading = false)
            }
        }
    }

    fun startTimer() {
        if (_uiState.value.timerState == TimerState.IDLE || _uiState.value.timerState == TimerState.PAUSED) {
            val state = _uiState.value
            val totalMs = if (state.timerState == TimerState.IDLE) {
                state.workMinutes * 60 * 1000L
            } else {
                state.timeRemainingMs
            }

            _uiState.value = state.copy(
                timerState = TimerState.WORKING,
                totalTimeMs = totalMs
            )

            timerJob?.cancel()
            timerJob = viewModelScope.launch {
                while (_uiState.value.timeRemainingMs > 0 && _uiState.value.timerState == TimerState.WORKING) {
                    delay(1000)
                    val current = _uiState.value
                    val newRemaining = current.timeRemainingMs - 1000

                    if (newRemaining <= 0) {
                        onWorkComplete()
                    } else {
                        _uiState.value = current.copy(timeRemainingMs = newRemaining)
                    }
                }
            }
        }
    }

    fun pauseTimer() {
        timerJob?.cancel()
        _uiState.value = _uiState.value.copy(timerState = TimerState.PAUSED)
    }

    fun resetTimer() {
        timerJob?.cancel()
        val state = _uiState.value
        _uiState.value = state.copy(
            timerState = TimerState.IDLE,
            timeRemainingMs = state.workMinutes * 60 * 1000L,
            totalTimeMs = state.workMinutes * 60 * 1000L
        )
    }

    private fun onWorkComplete() {
        timerJob?.cancel()
        SoundHelper.playNotificationSound(context)
        val state = _uiState.value
        val workMs = state.workMinutes * 60 * 1000L
        val newCompletedPomodoros = state.completedPomodoros + 1
        val newTotalWorkMs = state.totalWorkMs + workMs

        _uiState.value = state.copy(
            timerState = TimerState.COMPLETED,
            completedPomodoros = newCompletedPomodoros,
            totalWorkMs = newTotalWorkMs
        )

        viewModelScope.launch {
            val points = (state.workMinutes * 1.5).toInt()
            pointsRepository.insertTransaction(
                PointsTransaction(
                    amount = points,
                    type = TransactionType.EARNED,
                    description = "Pomodoro completado"
                )
            )
            _uiState.value = _uiState.value.copy(pointsEarned = points)
        }
    }

    fun startBreak() {
        val state = _uiState.value
        _uiState.value = state.copy(
            timerState = TimerState.BREAK,
            timeRemainingMs = state.breakMinutes * 60 * 1000L,
            totalTimeMs = state.breakMinutes * 60 * 1000L
        )

        timerJob?.cancel()
        timerJob = viewModelScope.launch {
            while (_uiState.value.timeRemainingMs > 0 && _uiState.value.timerState == TimerState.BREAK) {
                delay(1000)
                val current = _uiState.value
                val newRemaining = current.timeRemainingMs - 1000

                if (newRemaining <= 0) {
                    onBreakComplete()
                } else {
                    _uiState.value = current.copy(timeRemainingMs = newRemaining)
                }
            }
        }
    }

    private fun onBreakComplete() {
        timerJob?.cancel()
        SoundHelper.playNotificationSound(context)
        val state = _uiState.value
        _uiState.value = state.copy(
            timerState = TimerState.IDLE,
            timeRemainingMs = state.workMinutes * 60 * 1000L,
            totalTimeMs = state.workMinutes * 60 * 1000L
        )
    }

    fun skipBreak() {
        timerJob?.cancel()
        val state = _uiState.value
        _uiState.value = state.copy(
            timerState = TimerState.IDLE,
            timeRemainingMs = state.workMinutes * 60 * 1000L,
            totalTimeMs = state.workMinutes * 60 * 1000L
        )
    }

    fun updateWorkMinutes(minutes: Int) {
        if (_uiState.value.timerState == TimerState.IDLE) {
            val newMinutes = minutes.coerceIn(5, 120)
            _uiState.value = _uiState.value.copy(
                workMinutes = newMinutes,
                timeRemainingMs = newMinutes * 60 * 1000L,
                totalTimeMs = newMinutes * 60 * 1000L
            )
        }
    }

    fun updateBreakMinutes(minutes: Int) {
        if (_uiState.value.timerState == TimerState.IDLE || _uiState.value.timerState == TimerState.COMPLETED) {
            _uiState.value = _uiState.value.copy(breakMinutes = minutes.coerceIn(1, 30))
        }
    }

    override fun onCleared() {
        super.onCleared()
        timerJob?.cancel()
    }
}
