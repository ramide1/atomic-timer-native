package com.atomictimer.ui.screens.task

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.Remove
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.hilt.navigation.compose.hiltViewModel
import com.atomictimer.R
import com.atomictimer.util.DateUtils

private val colorOptions = listOf(
    "#FF6D3A", "#3A5A8C", "#4CAF50", "#9C27B0",
    "#F44336", "#FF9800", "#795548", "#607D8B"
)

private val emojiOptions = listOf(
    "📋", "📚", "💼", "🏠", "💪", "🎨", "🧘", "🎯",
    "💻", "🎵", "🏃", "✍️", "🔬", "📱", "🎮", "🌡️"
)

private val categoryOptions = listOf(
    R.string.category_study, R.string.category_work, R.string.category_exercise, R.string.category_home,
    R.string.category_personal, R.string.category_health, R.string.category_other
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun TaskFormScreen(
    taskId: Long? = null,
    onBackClick: () -> Unit,
    viewModel: TaskFormViewModel = hiltViewModel()
) {
    val uiState by viewModel.uiState.collectAsState()
    var showDatePicker by remember { mutableStateOf(false) }

    LaunchedEffect(taskId) {
        if (taskId != null && taskId > 0) {
            viewModel.loadTask(taskId)
        }
    }

    LaunchedEffect(uiState.isSaved) {
        if (uiState.isSaved) {
            viewModel.resetSaved()
            onBackClick()
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(if (uiState.isEditing) stringResource(R.string.tasks_edit) else stringResource(R.string.tasks_new)) },
                navigationIcon = {
                    IconButton(onClick = onBackClick) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = stringResource(R.string.calendar_skip))
                    }
                },
                windowInsets = TopAppBarDefaults.windowInsets
            )
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            OutlinedTextField(
                value = uiState.name,
                onValueChange = { viewModel.updateName(it) },
                label = { Text(stringResource(R.string.tasks_name)) },
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                isError = uiState.error != null,
                supportingText = uiState.error?.let { errorRes -> { Text(stringResource(errorRes)) } }
            )

            OutlinedTextField(
                value = uiState.description,
                onValueChange = { viewModel.updateDescription(it) },
                label = { Text(stringResource(R.string.tasks_description)) },
                modifier = Modifier.fillMaxWidth(),
                minLines = 2,
                maxLines = 4
            )

            Text(stringResource(R.string.tasks_emoji), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                emojiOptions.forEach { emoji ->
                    FilterChip(
                        selected = uiState.emoji == emoji,
                        onClick = { viewModel.updateEmoji(emoji) },
                        label = { Text(emoji) },
                        colors = FilterChipDefaults.filterChipColors(
                            selectedContainerColor = MaterialTheme.colorScheme.primaryContainer
                        )
                    )
                }
            }

            Text(stringResource(R.string.tasks_color), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                colorOptions.take(4).forEach { hex ->
                    Box(
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(Color(android.graphics.Color.parseColor(hex)))
                            .border(
                                width = if (uiState.colorHex == hex) 3.dp else 0.dp,
                                color = MaterialTheme.colorScheme.onSurface,
                                shape = CircleShape
                            )
                            .clickable { viewModel.updateColor(hex) }
                    )
                }
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                colorOptions.drop(4).forEach { hex ->
                    Box(
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(Color(android.graphics.Color.parseColor(hex)))
                            .border(
                                width = if (uiState.colorHex == hex) 3.dp else 0.dp,
                                color = MaterialTheme.colorScheme.onSurface,
                                shape = CircleShape
                            )
                            .clickable { viewModel.updateColor(hex) }
                    )
                }
            }

            Text(stringResource(R.string.tasks_category), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp)
            ) {
                categoryOptions.forEach { categoryRes ->
                    val categoryName = stringResource(categoryRes)
                    FilterChip(
                        selected = uiState.category == categoryName,
                        onClick = { viewModel.updateCategory(categoryName) },
                        label = { Text(categoryName) }
                    )
                }
            }

            Text(stringResource(R.string.tasks_pomodoro), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            Card(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(stringResource(R.string.tasks_work_min))
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            IconButton(onClick = { viewModel.updateWorkMinutes(uiState.pomodoroWorkMinutes - 5) }) {
                                Icon(Icons.Default.Remove, contentDescription = stringResource(R.string.tasks_work_min))
                            }
                            Text(
                                text = "${uiState.pomodoroWorkMinutes}",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold
                            )
                            IconButton(onClick = { viewModel.updateWorkMinutes(uiState.pomodoroWorkMinutes + 5) }) {
                                Icon(Icons.Default.Add, contentDescription = stringResource(R.string.tasks_work_min))
                            }
                        }
                    }
                    Spacer(modifier = Modifier.height(8.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(stringResource(R.string.tasks_break_min))
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            IconButton(onClick = { viewModel.updateBreakMinutes(uiState.pomodoroBreakMinutes - 1) }) {
                                Icon(Icons.Default.Remove, contentDescription = stringResource(R.string.tasks_break_min))
                            }
                            Text(
                                text = "${uiState.pomodoroBreakMinutes}",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold
                            )
                            IconButton(onClick = { viewModel.updateBreakMinutes(uiState.pomodoroBreakMinutes + 1) }) {
                                Icon(Icons.Default.Add, contentDescription = stringResource(R.string.tasks_break_min))
                            }
                        }
                    }
                }
            }

            Text(stringResource(R.string.tasks_points_difficulty), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            Card(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(stringResource(R.string.tasks_base_points))
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            IconButton(onClick = { viewModel.updateBasePoints(uiState.basePoints - 1) }) {
                                Icon(Icons.Default.Remove, contentDescription = stringResource(R.string.tasks_base_points))
                            }
                            Text(
                                text = "${uiState.basePoints}",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold
                            )
                            IconButton(onClick = { viewModel.updateBasePoints(uiState.basePoints + 1) }) {
                                Icon(Icons.Default.Add, contentDescription = stringResource(R.string.tasks_base_points))
                            }
                        }
                    }
                    Spacer(modifier = Modifier.height(8.dp))
                    Text(stringResource(R.string.tasks_difficulty, uiState.difficulty))
                    Slider(
                        value = uiState.difficulty,
                        onValueChange = { viewModel.updateDifficulty(it) },
                        valueRange = 0.5f..3.0f,
                        steps = 5
                    )
                    Text(
                        text = stringResource(R.string.tasks_final_points, (uiState.basePoints * uiState.difficulty).toInt()),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.primary,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }

            Text(stringResource(R.string.tasks_schedule), style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
            Card(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp)
            ) {
                Column(modifier = Modifier.padding(16.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(
                                Icons.Default.CalendarMonth,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary
                            )
                            Spacer(modifier = Modifier.width(8.dp))
                            Text(stringResource(R.string.tasks_schedule_task))
                        }
                        Checkbox(
                            checked = uiState.scheduleEnabled,
                            onCheckedChange = { viewModel.toggleSchedule() }
                        )
                    }

                    if (uiState.scheduleEnabled) {
                        Spacer(modifier = Modifier.height(12.dp))

                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(8.dp))
                                .background(MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f))
                                .clickable { showDatePicker = true }
                                .padding(12.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = stringResource(R.string.tasks_date, DateUtils.formatDate(uiState.scheduleDate)),
                                style = MaterialTheme.typography.bodyMedium
                            )
                            Icon(
                                Icons.Default.CalendarMonth,
                                contentDescription = stringResource(R.string.tasks_date, ""),
                                tint = MaterialTheme.colorScheme.primary
                            )
                        }

                        Spacer(modifier = Modifier.height(12.dp))

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column {
                                Text(stringResource(R.string.tasks_start_time), style = MaterialTheme.typography.labelSmall)
                                Text(
                                    text = uiState.scheduleStartTime,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                IconButton(
                                    onClick = {
                                        val newMinute = if (uiState.scheduleStartMinute <= 0) 45 else uiState.scheduleStartMinute - 15
                                        val newHour = if (uiState.scheduleStartMinute <= 0) {
                                            if (uiState.scheduleStartHour > 0) uiState.scheduleStartHour - 1 else 23
                                        } else uiState.scheduleStartHour
                                        viewModel.updateScheduleStartTime(newHour, newMinute)
                                    }
                                ) {
                                    Text("-", style = MaterialTheme.typography.titleLarge)
                                }
                                IconButton(
                                    onClick = {
                                        val newMinute = if (uiState.scheduleStartMinute >= 45) 0 else uiState.scheduleStartMinute + 15
                                        val newHour = if (uiState.scheduleStartMinute >= 45) {
                                            if (uiState.scheduleStartHour < 23) uiState.scheduleStartHour + 1 else 0
                                        } else uiState.scheduleStartHour
                                        viewModel.updateScheduleStartTime(newHour, newMinute)
                                    }
                                ) {
                                    Text("+", style = MaterialTheme.typography.titleLarge)
                                }
                            }
                            Column(horizontalAlignment = Alignment.End) {
                                Text(stringResource(R.string.tasks_end_time), style = MaterialTheme.typography.labelSmall)
                                Text(
                                    text = uiState.scheduleEndTime,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                IconButton(
                                    onClick = {
                                        val newMinute = if (uiState.scheduleEndMinute <= 0) 45 else uiState.scheduleEndMinute - 15
                                        val newHour = if (uiState.scheduleEndMinute <= 0) {
                                            if (uiState.scheduleEndHour > 0) uiState.scheduleEndHour - 1 else 23
                                        } else uiState.scheduleEndHour
                                        viewModel.updateScheduleEndTime(newHour, newMinute)
                                    }
                                ) {
                                    Text("-", style = MaterialTheme.typography.titleLarge)
                                }
                                IconButton(
                                    onClick = {
                                        val newMinute = if (uiState.scheduleEndMinute >= 45) 0 else uiState.scheduleEndMinute + 15
                                        val newHour = if (uiState.scheduleEndMinute >= 45) {
                                            if (uiState.scheduleEndHour < 23) uiState.scheduleEndHour + 1 else 0
                                        } else uiState.scheduleEndHour
                                        viewModel.updateScheduleEndTime(newHour, newMinute)
                                    }
                                ) {
                                    Text("+", style = MaterialTheme.typography.titleLarge)
                                }
                            }
                        }

                        if (uiState.scheduleDurationMinutes > 0) {
                            Spacer(modifier = Modifier.height(8.dp))
                            Text(
                                text = pluralStringResource(R.plurals.tasks_duration, uiState.scheduleDurationMinutes, uiState.scheduleDurationMinutes),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.primary
                            )
                        } else if (uiState.scheduleEnabled) {
                            Spacer(modifier = Modifier.height(8.dp))
                            Text(
                                text = stringResource(R.string.tasks_end_after_start),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.error
                            )
                        }
                    }
                }
            }

            Spacer(modifier = Modifier.height(8.dp))

            Button(
                onClick = { viewModel.saveTask() },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp),
                enabled = !uiState.isSaving && uiState.name.isNotBlank(),
                shape = RoundedCornerShape(12.dp)
            ) {
                Text(
                    text = if (uiState.isSaving) {
                        stringResource(R.string.tasks_saving)
                    } else if (uiState.scheduleEnabled) {
                        stringResource(R.string.tasks_create_schedule)
                    } else if (uiState.isEditing) {
                        stringResource(R.string.tasks_save_changes)
                    } else {
                        stringResource(R.string.tasks_create)
                    },
                    style = MaterialTheme.typography.titleMedium
                )
            }

            Spacer(modifier = Modifier.height(16.dp))
        }
    }

    if (showDatePicker) {
        val datePickerState = rememberDatePickerState(
            initialSelectedDateMillis = uiState.scheduleDate
        )
        DatePickerDialog(
            onDismissRequest = { showDatePicker = false },
            confirmButton = {
                TextButton(onClick = {
                    datePickerState.selectedDateMillis?.let {
                        viewModel.updateScheduleDate(it)
                    }
                    showDatePicker = false
                }) {
                    Text("OK")
                }
            },
            dismissButton = {
                TextButton(onClick = { showDatePicker = false }) {
                    Text(stringResource(R.string.calendar_cancel))
                }
            }
        ) {
            DatePicker(state = datePickerState)
        }
    }
}

@Composable
private fun Card(
    modifier: Modifier = Modifier,
    shape: RoundedCornerShape = RoundedCornerShape(12.dp),
    content: @Composable () -> Unit
) {
    androidx.compose.material3.Card(
        modifier = modifier,
        shape = shape,
        colors = androidx.compose.material3.CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.5f)
        )
    ) {
        content()
    }
}
