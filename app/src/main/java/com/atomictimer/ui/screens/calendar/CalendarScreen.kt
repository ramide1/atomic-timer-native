package com.atomictimer.ui.screens.calendar

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.hilt.navigation.compose.hiltViewModel
import com.atomictimer.R
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.domain.model.Task
import com.atomictimer.util.DateUtils
import java.util.Calendar

@Composable
private fun getDayNames(): List<String> {
    return listOf(
        stringResource(R.string.day_monday_short),
        stringResource(R.string.day_tuesday_short),
        stringResource(R.string.day_wednesday_short),
        stringResource(R.string.day_thursday_short),
        stringResource(R.string.day_friday_short),
        stringResource(R.string.day_saturday_short),
        stringResource(R.string.day_sunday_short)
    )
}

@Composable
private fun getMonthNames(): List<String> {
    return listOf(
        stringResource(R.string.month_january),
        stringResource(R.string.month_february),
        stringResource(R.string.month_march),
        stringResource(R.string.month_april),
        stringResource(R.string.month_may),
        stringResource(R.string.month_june),
        stringResource(R.string.month_july),
        stringResource(R.string.month_august),
        stringResource(R.string.month_september),
        stringResource(R.string.month_october),
        stringResource(R.string.month_november),
        stringResource(R.string.month_december)
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CalendarScreen(
    onTaskClick: (Long) -> Unit,
    viewModel: CalendarViewModel = hiltViewModel()
) {
    val uiState by viewModel.uiState.collectAsState()

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.calendar_title)) },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primary,
                    titleContentColor = Color.White
                )
            )
        },
        floatingActionButton = {
            if (uiState.availableTasks.isNotEmpty()) {
                FloatingActionButton(
                    onClick = { viewModel.showTaskSelector() },
                    containerColor = MaterialTheme.colorScheme.primary
                ) {
                    Icon(Icons.Default.Add, contentDescription = "Programar tarea")
                }
            }
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
        ) {
            MonthHeader(
                month = uiState.currentMonth,
                year = uiState.currentYear,
                onPrevious = { viewModel.previousMonth() },
                onNext = { viewModel.nextMonth() }
            )

            DayOfWeekHeader()

            MonthGrid(
                year = uiState.currentYear,
                month = uiState.currentMonth,
                selectedDate = uiState.selectedDate,
                scheduledTasks = uiState.scheduledTasks,
                onDateClick = { viewModel.selectDate(it) }
            )

            Spacer(modifier = Modifier.height(8.dp))

            DayHeader(
                date = uiState.selectedDate,
                taskCount = uiState.selectedDateTasks.size
            )

            if (uiState.selectedDateTasks.isEmpty()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = stringResource(R.string.calendar_no_tasks),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            } else {
                LazyColumn(
                    modifier = Modifier
                        .fillMaxWidth()
                        .weight(1f)
                        .padding(horizontal = 16.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    item { Spacer(modifier = Modifier.height(4.dp)) }
                    items(uiState.selectedDateTasks) { scheduledTask ->
                        ScheduledTaskItem(
                            scheduledTask = scheduledTask,
                            onStart = { onTaskClick(scheduledTask.id) },
                            onComplete = { viewModel.completeScheduledTask(scheduledTask) },
                            onDelete = { viewModel.deleteScheduledTask(scheduledTask) },
                            onSkip = { viewModel.skipScheduledTask(scheduledTask) }
                        )
                    }
                    item { Spacer(modifier = Modifier.height(80.dp)) }
                }
            }
        }
    }

    if (uiState.showTaskSelectorDialog) {
        TaskSelectorDialog(
            tasks = uiState.availableTasks,
            onDismiss = { viewModel.hideTaskSelector() },
            onSelectTask = { viewModel.selectTaskToSchedule(it) }
        )
    }

    if (uiState.showScheduleDialog && uiState.taskToSchedule != null) {
        ScheduleTaskDialog(
            task = uiState.taskToSchedule!!,
            onDismiss = { viewModel.hideScheduleDialog() },
            onSchedule = { startHour, startMinute, endHour, endMinute ->
                viewModel.scheduleTask(startHour, startMinute, endHour, endMinute)
            }
        )
    }
}

@Composable
fun MonthHeader(
    month: Int,
    year: Int,
    onPrevious: () -> Unit,
    onNext: () -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        IconButton(onClick = onPrevious) {
            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Mes anterior")
        }
        val monthNames = getMonthNames()
        Text(
            text = "${monthNames[month]} $year",
            style = MaterialTheme.typography.titleLarge,
            fontWeight = FontWeight.Bold
        )
        IconButton(onClick = onNext) {
            Icon(Icons.AutoMirrored.Filled.ArrowForward, contentDescription = "Mes siguiente")
        }
    }
}

@Composable
fun DayOfWeekHeader() {
    val dayNames = getDayNames()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 8.dp),
        horizontalArrangement = Arrangement.SpaceEvenly
    ) {
        dayNames.forEach { day ->
            Text(
                text = day,
                style = MaterialTheme.typography.labelMedium,
                modifier = Modifier.weight(1f),
                textAlign = TextAlign.Center,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
fun MonthGrid(
    year: Int,
    month: Int,
    selectedDate: Long,
    scheduledTasks: Map<Long, List<ScheduledTask>>,
    onDateClick: (Long) -> Unit
) {
    val calendar = Calendar.getInstance().apply {
        set(year, month, 1)
    }
    val daysInMonth = calendar.getActualMaximum(Calendar.DAY_OF_MONTH)
    val firstDayOfWeek = calendar.get(Calendar.DAY_OF_WEEK) - 1
    val adjustedFirstDay = if (firstDayOfWeek == 0) 6 else firstDayOfWeek - 1

    val today = Calendar.getInstance().apply {
        set(Calendar.HOUR_OF_DAY, 0)
        set(Calendar.MINUTE, 0)
        set(Calendar.SECOND, 0)
        set(Calendar.MILLISECOND, 0)
    }.timeInMillis

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 8.dp)
    ) {
        var currentDay = 1
        val rows = ((daysInMonth + adjustedFirstDay + 6) / 7)

        for (row in 0 until rows) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceEvenly
            ) {
                for (col in 0 until 7) {
                    val dayIndex = row * 7 + col
                    if (dayIndex < adjustedFirstDay || currentDay > daysInMonth) {
                        Box(modifier = Modifier.weight(1f).height(40.dp))
                    } else {
                        val day = currentDay
                        val dateCalendar = Calendar.getInstance().apply {
                            set(year, month, day)
                            set(Calendar.HOUR_OF_DAY, 0)
                            set(Calendar.MINUTE, 0)
                            set(Calendar.SECOND, 0)
                            set(Calendar.MILLISECOND, 0)
                        }
                        val date = dateCalendar.timeInMillis
                        val hasScheduledTasks = scheduledTasks[date]?.isNotEmpty() == true
                        val isSelected = date == selectedDate
                        val isToday = date == today

                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(40.dp)
                                .padding(2.dp)
                                .clip(CircleShape)
                                .background(
                                    when {
                                        isSelected -> MaterialTheme.colorScheme.primary
                                        isToday -> MaterialTheme.colorScheme.primaryContainer
                                        else -> Color.Transparent
                                    }
                                )
                                .clickable { onDateClick(date) },
                            contentAlignment = Alignment.Center
                        ) {
                            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                                Text(
                                    text = "$day",
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = when {
                                        isSelected -> MaterialTheme.colorScheme.onPrimary
                                        isToday -> MaterialTheme.colorScheme.onPrimaryContainer
                                        else -> MaterialTheme.colorScheme.onSurface
                                    }
                                )
                                if (hasScheduledTasks) {
                                    Box(
                                        modifier = Modifier
                                            .size(4.dp)
                                            .clip(CircleShape)
                                            .background(
                                                if (isSelected) MaterialTheme.colorScheme.onPrimary
                                                else MaterialTheme.colorScheme.primary
                                            )
                                    )
                                }
                            }
                        }
                        currentDay++
                    }
                }
            }
        }
    }
}

@Composable
fun DayHeader(date: Long, taskCount: Int) {
    val dayName = when (DateUtils.getDayOfWeek(date)) {
        Calendar.MONDAY -> stringResource(R.string.day_monday)
        Calendar.TUESDAY -> stringResource(R.string.day_tuesday)
        Calendar.WEDNESDAY -> stringResource(R.string.day_wednesday)
        Calendar.THURSDAY -> stringResource(R.string.day_thursday)
        Calendar.FRIDAY -> stringResource(R.string.day_friday)
        Calendar.SATURDAY -> stringResource(R.string.day_saturday)
        Calendar.SUNDAY -> stringResource(R.string.day_sunday)
        else -> ""
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp, vertical = 8.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically
    ) {
        Column {
            Text(
                text = dayName,
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold
            )
            Text(
                text = DateUtils.formatDate(date),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        Text(
            text = pluralStringResource(R.plurals.calendar_tasks_count, taskCount, taskCount),
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.primary
        )
    }
}

@Composable
fun ScheduledTaskItem(
    scheduledTask: ScheduledTask,
    onStart: () -> Unit,
    onComplete: () -> Unit,
    onDelete: () -> Unit,
    onSkip: () -> Unit
) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        colors = CardDefaults.cardColors(
            containerColor = if (scheduledTask.isCompleted)
                MaterialTheme.colorScheme.tertiaryContainer.copy(alpha = 0.5f)
            else MaterialTheme.colorScheme.surface
        ),
        elevation = CardDefaults.cardElevation(defaultElevation = 2.dp)
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(12.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(
                modifier = Modifier
                    .weight(1f)
                    .clickable { onStart() }
            ) {
                Text(
                    text = scheduledTask.startTimeString + " - " + scheduledTask.endTimeString,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    color = if (scheduledTask.isCompleted)
                        MaterialTheme.colorScheme.onSurface.copy(alpha = 0.5f)
                    else MaterialTheme.colorScheme.onSurface
                )
                Text(
                    text = "${scheduledTask.durationMinutes} min",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                if (scheduledTask.isCompleted) {
                    Text(
                        text = stringResource(R.string.calendar_completed, scheduledTask.pointsEarned),
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.tertiary,
                        fontWeight = FontWeight.SemiBold
                    )
                }
            }

            if (!scheduledTask.isCompleted) {
                IconButton(onClick = onComplete) {
                    Icon(
                        Icons.Default.Check,
                        contentDescription = stringResource(R.string.calendar_complete),
                        tint = MaterialTheme.colorScheme.tertiary
                    )
                }
                IconButton(onClick = onSkip) {
                    Icon(
                        Icons.Default.Close,
                        contentDescription = stringResource(R.string.calendar_skip),
                        tint = MaterialTheme.colorScheme.error
                    )
                }
            }
            IconButton(onClick = onDelete) {
                Icon(
                    Icons.Default.Delete,
                    contentDescription = stringResource(R.string.calendar_delete),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TaskSelectorDialog(
    tasks: List<Task>,
    onDismiss: () -> Unit,
    onSelectTask: (Task) -> Unit
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.calendar_select_task)) },
        text = {
            Column {
                Text(
                    text = stringResource(R.string.calendar_select_task_desc),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
                Spacer(modifier = Modifier.height(12.dp))
                LazyColumn(
                    verticalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    items(tasks) { task ->
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { onSelectTask(task) },
                            shape = RoundedCornerShape(8.dp),
                            colors = CardDefaults.cardColors(
                                containerColor = MaterialTheme.colorScheme.surface
                            )
                        ) {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(12.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(40.dp)
                                        .clip(CircleShape)
                                        .background(
                                            Color(
                                                android.graphics.Color.parseColor(task.colorHex)
                                            ).copy(alpha = 0.2f)
                                        ),
                                    contentAlignment = Alignment.Center
                                ) {
                                    Text(
                                        text = task.emoji.ifEmpty { "📋" },
                                        style = MaterialTheme.typography.titleMedium
                                    )
                                }
                                Spacer(modifier = Modifier.width(12.dp))
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        text = task.name,
                                        style = MaterialTheme.typography.bodyLarge,
                                        fontWeight = FontWeight.Medium
                                    )
                                    Text(
                                        text = "${task.pomodoroWorkMinutes}min | ${task.basePoints}pts",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant
                                    )
                                }
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(R.string.calendar_cancel))
            }
        }
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ScheduleTaskDialog(
    task: Task,
    onDismiss: () -> Unit,
    onSchedule: (Int, Int, Int, Int) -> Unit
) {
    var startHour by remember { mutableIntStateOf(9) }
    var startMinute by remember { mutableIntStateOf(0) }
    var endHour by remember { mutableIntStateOf(10) }
    var endMinute by remember { mutableIntStateOf(0) }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.calendar_schedule_task)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(
                    text = stringResource(R.string.calendar_schedule_time),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(stringResource(R.string.calendar_start))
                    TimeSelector(
                        hour = startHour,
                        minute = startMinute,
                        onTimeChange = { h, m ->
                            startHour = h
                            startMinute = m
                        }
                    )
                }

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(stringResource(R.string.calendar_end))
                    TimeSelector(
                        hour = endHour,
                        minute = endMinute,
                        onTimeChange = { h, m ->
                            endHour = h
                            endMinute = m
                        }
                    )
                }

                val durationMinutes = (endHour * 60 + endMinute) - (startHour * 60 + startMinute)
                if (durationMinutes > 0) {
                    Text(
                        text = pluralStringResource(R.plurals.calendar_duration, durationMinutes, durationMinutes),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.primary
                    )
                    Text(
                        text = stringResource(R.string.calendar_estimated_points, (durationMinutes * 1.5).toInt()),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.tertiary
                    )
                } else {
                    Text(
                        text = stringResource(R.string.calendar_end_after_start),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error
                    )
                }
            }
        },
        confirmButton = {
            TextButton(
                onClick = { onSchedule(startHour, startMinute, endHour, endMinute) },
                enabled = (endHour * 60 + endMinute) > (startHour * 60 + startMinute)
            ) {
                Text(stringResource(R.string.calendar_schedule))
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(R.string.calendar_cancel))
            }
        }
    )
}

@Composable
fun TimeSelector(
    hour: Int,
    minute: Int,
    onTimeChange: (Int, Int) -> Unit
) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        IconButton(
            onClick = {
                val newHour = if (hour > 0) hour - 1 else 23
                onTimeChange(newHour, minute)
            }
        ) {
            Text("-", style = MaterialTheme.typography.titleLarge)
        }
        Text(
            text = "%02d:%02d".format(hour, minute),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.Bold,
            modifier = Modifier.padding(horizontal = 8.dp)
        )
        IconButton(
            onClick = {
                val newHour = if (hour < 23) hour + 1 else 0
                onTimeChange(newHour, minute)
            }
        ) {
            Text("+", style = MaterialTheme.typography.titleLarge)
        }
        Text(":", style = MaterialTheme.typography.titleLarge)
        IconButton(
            onClick = {
                val newMinute = if (minute >= 45) 0 else minute + 15
                val newHour = if (minute >= 45 && hour < 23) hour + 1 else if (minute >= 45 && hour == 23) 0 else hour
                onTimeChange(newHour, newMinute)
            }
        ) {
            Text("+15", style = MaterialTheme.typography.labelMedium)
        }
    }
}
