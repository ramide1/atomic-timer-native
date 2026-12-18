package com.atomictimer.ui.navigation

import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.Psychology
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.Psychology
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import com.atomictimer.R
import com.atomictimer.ui.screens.analysis.AnalysisScreen
import com.atomictimer.ui.screens.calendar.CalendarScreen
import com.atomictimer.ui.screens.points.PointsScreen
import com.atomictimer.ui.screens.settings.SettingsScreen
import com.atomictimer.ui.screens.task.TaskFormScreen
import com.atomictimer.ui.screens.task.TaskListScreen
import com.atomictimer.ui.screens.timer.TimerScreen

sealed class Screen(val route: String, val labelResId: Int, val icon: ImageVector) {
    data object Calendar : Screen("calendar", R.string.nav_calendar, Icons.Default.CalendarMonth)
    data object Tasks : Screen("tasks", R.string.nav_tasks, Icons.Default.CheckCircle)
    data object Timer : Screen("timer/{scheduledTaskId}", R.string.timer_title, Icons.Default.Psychology) {
        fun createRoute(scheduledTaskId: Long) = "timer/$scheduledTaskId"
    }
    data object Points : Screen("points", R.string.nav_points, Icons.Default.Star)
    data object Analysis : Screen("analysis", R.string.nav_analysis, Icons.Default.Psychology)
    data object Settings : Screen("settings", R.string.nav_settings, Icons.Default.Settings)
}

sealed class ScreenWithoutBottomBar(val route: String) {
    data object TaskForm : ScreenWithoutBottomBar("task_form?taskId={taskId}") {
        fun createRoute(taskId: Long? = null): String {
            return if (taskId != null && taskId > 0) "task_form?taskId=$taskId" else "task_form"
        }
    }
}

val bottomNavItems = listOf(
    Screen.Calendar,
    Screen.Tasks,
    Screen.Points,
    Screen.Analysis,
    Screen.Settings
)

@Composable
fun AtomicTimerNavHost() {
    val navController = rememberNavController()
    val navBackStackEntry by navController.currentBackStackEntryAsState()
    val currentDestination = navBackStackEntry?.destination

    val showBottomBar = bottomNavItems.any { screen ->
        currentDestination?.hierarchy?.any { it.route == screen.route } == true
    }

    Scaffold(
        bottomBar = {
            if (showBottomBar) {
                NavigationBar {
                    bottomNavItems.forEach { screen ->
                        NavigationBarItem(
                            icon = { Icon(screen.icon, contentDescription = stringResource(screen.labelResId)) },
                            label = {
                            Text(
                                stringResource(screen.labelResId),
                                maxLines = 1,
                                style = MaterialTheme.typography.labelSmall
                            )
                        },
                            selected = currentDestination?.hierarchy?.any { it.route == screen.route } == true,
                            onClick = {
                                navController.navigate(screen.route) {
                                    popUpTo(navController.graph.findStartDestination().id) {
                                        saveState = true
                                    }
                                    launchSingleTop = true
                                    restoreState = true
                                }
                            }
                        )
                    }
                }
            }
        }
    ) { innerPadding ->
        NavHost(
            navController = navController,
            startDestination = Screen.Calendar.route,
            modifier = Modifier.padding(innerPadding)
        ) {
            composable(Screen.Calendar.route) {
                CalendarScreen(
                    onTaskClick = { scheduledTaskId ->
                        navController.navigate(Screen.Timer.createRoute(scheduledTaskId))
                    }
                )
            }

            composable(Screen.Tasks.route) {
                TaskListScreen(
                    onTaskClick = { taskId ->
                        navController.navigate(ScreenWithoutBottomBar.TaskForm.createRoute(taskId))
                    },
                    onAddTaskClick = {
                        navController.navigate(ScreenWithoutBottomBar.TaskForm.createRoute())
                    }
                )
            }

            composable(
                route = ScreenWithoutBottomBar.TaskForm.route,
                arguments = listOf(
                    navArgument("taskId") {
                        type = NavType.LongType
                        defaultValue = -1L
                    }
                )
            ) { backStackEntry ->
                val taskId = backStackEntry.arguments?.getLong("taskId")?.takeIf { it > 0 }
                TaskFormScreen(
                    taskId = taskId,
                    onBackClick = { navController.popBackStack() }
                )
            }

            composable(
                route = Screen.Timer.route,
                arguments = listOf(
                    navArgument("scheduledTaskId") { type = NavType.LongType }
                )
            ) {
                TimerScreen(
                    onBackClick = { navController.popBackStack() }
                )
            }

            composable(Screen.Points.route) {
                PointsScreen()
            }

            composable(Screen.Analysis.route) {
                AnalysisScreen()
            }

            composable(Screen.Settings.route) {
                SettingsScreen()
            }
        }
    }
}
