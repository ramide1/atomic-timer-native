package com.atomictimer.ui.screens.analysis

import android.content.Context
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.R
import com.atomictimer.data.CoreClient
import com.atomictimer.data.ai.AiAnalyzer
import com.atomictimer.util.AiConfig
import com.atomictimer.util.DateUtils
import com.atomictimer.util.PreferencesManager
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.util.Calendar
import java.util.TimeZone
import javax.inject.Inject

/** Reporte local tal como lo devuelve el core Rust. */
data class AnalysisReportModel(
    val scheduledTotal: Int,
    val completed: Int,
    val skipped: Int,
    val completionRate: Float,
    val pomodoros: Int,
    val workMinutes: Long,
    val points: Int,
    val activeDays: Int,
    val currentStreak: Int,
    val longestStreak: Int,
    val bestHour: Int?,
    val recommendations: List<String>,
    val rawJson: String
)

data class AnalysisUiState(
    val period: Int = 0, // 0 hoy, 1 semana, 2 mes
    val isLoading: Boolean = true,
    val report: AnalysisReportModel? = null,
    val aiConfig: AiConfig = AiConfig(),
    val aiConfigExpanded: Boolean = false,
    val aiText: String = "",
    val isAnalyzing: Boolean = false,
    val error: String? = null
)

@HiltViewModel
class AnalysisViewModel @Inject constructor(
    @ApplicationContext private val context: Context
) : ViewModel() {

    private val _uiState = MutableStateFlow(AnalysisUiState())
    val uiState: StateFlow<AnalysisUiState> = _uiState.asStateFlow()

    init {
        loadReport()
        viewModelScope.launch {
            PreferencesManager.getAiConfig(context).collect { config ->
                _uiState.value = _uiState.value.copy(aiConfig = config)
            }
        }
    }

    fun setPeriod(period: Int) {
        _uiState.value = _uiState.value.copy(period = period)
        loadReport()
    }

    fun toggleAiConfig() {
        _uiState.value = _uiState.value.copy(
            aiConfigExpanded = !_uiState.value.aiConfigExpanded
        )
    }

    fun updateApiKey(value: String) = updateConfig { it.copy(apiKey = value) }

    fun updateEndpoint(value: String) = updateConfig { it.copy(endpoint = value) }

    fun updateModel(value: String) = updateConfig { it.copy(model = value) }

    private fun updateConfig(transform: (AiConfig) -> AiConfig) {
        _uiState.value = _uiState.value.copy(aiConfig = transform(_uiState.value.aiConfig))
    }

    fun analyzeWithAi() {
        val state = _uiState.value
        val report = state.report
        if (report == null) return
        if (state.aiConfig.apiKey.isBlank()) {
            _uiState.value = state.copy(
                error = context.getString(R.string.analysis_api_key_required),
                aiConfigExpanded = true
            )
            return
        }
        viewModelScope.launch {
            PreferencesManager.setAiConfig(context, state.aiConfig)
            _uiState.value = _uiState.value.copy(isAnalyzing = true, aiText = "", error = null)
            AiAnalyzer.analyze(state.aiConfig, report.rawJson)
                .onSuccess { text ->
                    _uiState.value = _uiState.value.copy(isAnalyzing = false, aiText = text)
                }
                .onFailure { error ->
                    _uiState.value = _uiState.value.copy(
                        isAnalyzing = false,
                        error = error.message ?: "Error al consultar la IA"
                    )
                }
        }
    }

    fun dismissError() {
        _uiState.value = _uiState.value.copy(error = null)
    }

    private fun loadReport() {
        viewModelScope.launch {
            _uiState.value = _uiState.value.copy(isLoading = true, error = null)
            runCatching {
                val period = _uiState.value.period
                val start = periodStart(period)
                val end = DateUtils.getEndOfDay(System.currentTimeMillis())
                val offsetMinutes =
                    TimeZone.getDefault().getOffset(System.currentTimeMillis()) / 60_000
                withContext(Dispatchers.IO) {
                    CoreClient.analysisLocal(start, end, offsetMinutes)
                }
            }.onSuccess { json ->
                _uiState.value = _uiState.value.copy(
                    isLoading = false,
                    report = reportFrom(json)
                )
            }.onFailure { error ->
                _uiState.value = _uiState.value.copy(
                    isLoading = false,
                    error = error.message
                )
            }
        }
    }

    private fun periodStart(period: Int): Long {
        val daysBack = when (period) {
            1 -> 6
            2 -> 29
            else -> 0
        }
        val calendar = Calendar.getInstance().apply {
            add(Calendar.DAY_OF_YEAR, -daysBack)
        }
        return DateUtils.getStartOfDay(calendar.timeInMillis)
    }

    private fun reportFrom(json: JSONObject): AnalysisReportModel {
        val recommendations = json.optJSONArray("recommendations")?.let { array ->
            (0 until array.length()).map { array.getString(it) }
        } ?: emptyList()
        return AnalysisReportModel(
            scheduledTotal = json.optInt("scheduled_total"),
            completed = json.optInt("scheduled_completed"),
            skipped = json.optInt("scheduled_skipped"),
            completionRate = json.optDouble("completion_rate", 0.0).toFloat(),
            pomodoros = json.optInt("pomodoros_completed"),
            workMinutes = json.optLong("work_minutes"),
            points = json.optInt("points_earned"),
            activeDays = json.optInt("active_days"),
            currentStreak = json.optInt("current_streak"),
            longestStreak = json.optInt("longest_streak"),
            bestHour = if (json.isNull("best_hour")) null else json.optInt("best_hour"),
            recommendations = recommendations,
            rawJson = json.toString(2)
        )
    }
}
