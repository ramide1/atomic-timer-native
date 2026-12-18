package com.atomictimer.ui.screens.timer

import android.content.Context
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.R
import com.atomictimer.data.CoreClient
import com.atomictimer.data.CoreEvents
import com.atomictimer.data.TimerSnapshot
import com.atomictimer.data.TimerUpdate
import com.atomictimer.data.repository.ScheduledTaskRepository
import com.atomictimer.data.repository.TaskRepository
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.util.SoundHelper
import com.atomictimer.util.TimerAlarms
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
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

/**
 * Timer de la pantalla de pomodoro. La máquina de estados y la persistencia
 * viven en el core Rust; acá solo se refleja el estado y se programan las
 * alarmas del sistema.
 */
@HiltViewModel
class TimerViewModel @Inject constructor(
    savedStateHandle: SavedStateHandle,
    @ApplicationContext private val context: Context,
    private val scheduledTaskRepository: ScheduledTaskRepository,
    private val taskRepository: TaskRepository
) : ViewModel() {

    private val scheduledTaskId: Long = savedStateHandle.get<Long>("scheduledTaskId") ?: 0L

    private val _uiState = MutableStateFlow(TimerUiState())
    val uiState: StateFlow<TimerUiState> = _uiState.asStateFlow()

    private var tickJob: Job? = null

    init {
        loadScheduledTask()
    }

    private fun loadScheduledTask() {
        viewModelScope.launch {
            val scheduled = scheduledTaskRepository.getScheduledTaskById(scheduledTaskId)
            if (scheduled == null) {
                _uiState.value = _uiState.value.copy(isLoading = false)
                return@launch
            }

            val restored = CoreClient.timerRestore()
            val snapshot = if (restored != null &&
                CoreClient.timerScheduledTaskId() == scheduledTaskId
            ) {
                if (restored.pointsAwarded > 0) onPointsAwarded(restored.pointsAwarded)
                restored.snapshot
            } else {
                CoreClient.timerStartForScheduled(scheduledTaskId)
            }

            _uiState.value = _uiState.value.copy(
                scheduledTask = scheduled,
                taskName = taskRepository.getTaskById(scheduled.taskId)?.name
                    ?: context.getString(R.string.timer_task_fallback),
                isLoading = false
            )
            applySnapshot(snapshot)
            if (snapshot.isRunning) {
                startTicking()
                scheduleAlarm(snapshot)
            }
        }
    }

    fun startTimer() {
        viewModelScope.launch {
            val update = when (_uiState.value.timerState) {
                TimerState.IDLE -> CoreClient.timerStartCountdown()
                TimerState.PAUSED -> CoreClient.timerResume()
                else -> return@launch
            }
            applyUpdate(update)
            if (update.snapshot.isRunning) startTicking()
        }
    }

    fun pauseTimer() {
        viewModelScope.launch {
            val update = CoreClient.timerPause()
            applyUpdate(update)
            if (!update.snapshot.isRunning) stopTicking()
        }
    }

    fun resetTimer() {
        viewModelScope.launch {
            stopTicking()
            applyUpdate(CoreClient.timerReset())
        }
    }

    fun startBreak() {
        viewModelScope.launch {
            val update = CoreClient.timerStartBreak()
            applyUpdate(update)
            if (update.snapshot.isRunning) startTicking()
        }
    }

    fun skipBreak() {
        viewModelScope.launch {
            stopTicking()
            applyUpdate(CoreClient.timerSkipBreak())
        }
    }

    fun updateWorkMinutes(minutes: Int) {
        viewModelScope.launch {
            if (CoreClient.timerSetWorkMinutes(minutes.coerceIn(5, 120))) {
                CoreClient.timerSnapshot()?.let(::applySnapshot)
            }
        }
    }

    fun updateBreakMinutes(minutes: Int) {
        viewModelScope.launch {
            if (CoreClient.timerSetBreakMinutes(minutes.coerceIn(1, 30))) {
                CoreClient.timerSnapshot()?.let(::applySnapshot)
            }
        }
    }

    private fun startTicking() {
        if (tickJob?.isActive == true) return
        tickJob = viewModelScope.launch {
            while (isActive) {
                delay(1_000)
                val update = try {
                    // El core persiste el estado en SQLite en cada tick: fuera del hilo principal.
                    withContext(Dispatchers.Default) { CoreClient.timerTick() }
                } catch (_: IllegalStateException) {
                    break
                }
                applyUpdate(update)
                if (!update.snapshot.isRunning) break
            }
        }
    }

    private fun stopTicking() {
        tickJob?.cancel()
        tickJob = null
    }

    private fun applyUpdate(update: TimerUpdate) {
        if (update.pointsAwarded > 0) onPointsAwarded(update.pointsAwarded)
        applySnapshot(update.snapshot)
        when {
            update.snapshot.isRunning -> scheduleAlarm(update.snapshot)
            // Al terminar el trabajo se deja viva la alarma: es la que avisa
            // aunque la app esté en segundo plano.
            update.snapshot.state == "completed" && !update.snapshot.isBreak -> Unit
            else -> TimerAlarms.cancel(context)
        }
    }

    private fun applySnapshot(snapshot: TimerSnapshot) {
        _uiState.value = _uiState.value.copy(
            workMinutes = snapshot.workMinutes,
            breakMinutes = snapshot.breakMinutes,
            timeRemainingMs = snapshot.remainingMs,
            totalTimeMs = snapshot.totalMs,
            completedPomodoros = snapshot.completedPomodoros,
            totalWorkMs = snapshot.totalWorkMs,
            timerState = snapshot.toTimerState(),
            isCompleted = snapshot.state == "completed"
        )
    }

    private fun onPointsAwarded(points: Int) {
        SoundHelper.playNotificationSound(context)
        CoreEvents.notifyChanged()
        _uiState.value = _uiState.value.copy(
            pointsEarned = _uiState.value.pointsEarned + points
        )
    }

    private fun scheduleAlarm(snapshot: TimerSnapshot) {
        if (!snapshot.isRunning) return
        val triggerAt = System.currentTimeMillis() + snapshot.remainingMs
        val title = context.getString(
            if (snapshot.isBreak) R.string.alarm_break_done_title else R.string.alarm_pomodoro_done_title
        )
        val body = context.getString(
            if (snapshot.isBreak) R.string.alarm_break_done_body else R.string.alarm_pomodoro_done_body
        )
        TimerAlarms.schedule(context, triggerAt, title, body)
    }

    private fun TimerSnapshot.toTimerState(): TimerState = when {
        state == "running" && isBreak -> TimerState.BREAK
        state == "running" -> TimerState.WORKING
        state == "paused" -> TimerState.PAUSED
        state == "completed" -> TimerState.COMPLETED
        else -> TimerState.IDLE
    }

    override fun onCleared() {
        super.onCleared()
        stopTicking()
    }
}
