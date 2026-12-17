package com.atomictimer

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import dagger.hilt.android.HiltAndroidApp

@HiltAndroidApp
class AtomicTimerApp : Application() {

    override fun onCreate() {
        super.onCreate()
        createNotificationChannels()
    }

    private fun createNotificationChannels() {
        val taskChannel = NotificationChannel(
            TASK_CHANNEL_ID,
            "Tareas",
            NotificationManager.IMPORTANCE_HIGH
        ).apply {
            description = "Notificaciones de inicio y seguimiento de tareas"
        }

        val reminderChannel = NotificationChannel(
            REMINDER_CHANNEL_ID,
            "Recordatorios",
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply {
            description = "Recordatorios de tareas pendientes"
        }

        val pomodoroChannel = NotificationChannel(
            POMODORO_CHANNEL_ID,
            "Pomodoro",
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            description = "Estado del contador pomodoro"
        }

        val manager = getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(taskChannel)
        manager.createNotificationChannel(reminderChannel)
        manager.createNotificationChannel(pomodoroChannel)
    }

    companion object {
        const val TASK_CHANNEL_ID = "task_channel"
        const val REMINDER_CHANNEL_ID = "reminder_channel"
        const val POMODORO_CHANNEL_ID = "pomodoro_channel"
    }
}
