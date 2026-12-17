package com.atomictimer.ui.screens.points

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.atomictimer.data.repository.PointsRepository
import com.atomictimer.domain.model.PointsTransaction
import dagger.hilt.android.lifecycle.HiltViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import javax.inject.Inject

data class PointsUiState(
    val totalPoints: Int = 0,
    val earnedPoints: Int = 0,
    val spentPoints: Int = 0,
    val recentTransactions: List<PointsTransaction> = emptyList(),
    val isLoading: Boolean = true
)

@HiltViewModel
class PointsViewModel @Inject constructor(
    private val pointsRepository: PointsRepository
) : ViewModel() {

    private val _uiState = MutableStateFlow(PointsUiState())
    val uiState: StateFlow<PointsUiState> = _uiState.asStateFlow()

    init {
        loadPoints()
    }

    private fun loadPoints() {
        viewModelScope.launch {
            pointsRepository.getTotalPoints().collect { total ->
                _uiState.value = _uiState.value.copy(totalPoints = total)
            }
        }

        viewModelScope.launch {
            pointsRepository.getAllTransactions().collect { transactions ->
                val earned = transactions.filter { it.amount > 0 }.sumOf { it.amount }
                val spent = transactions.filter { it.amount < 0 }.sumOf { -it.amount }
                _uiState.value = _uiState.value.copy(
                    recentTransactions = transactions.take(10),
                    earnedPoints = earned,
                    spentPoints = spent,
                    isLoading = false
                )
            }
        }
    }
}
