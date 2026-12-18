package com.atomictimer

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import androidx.annotation.RequiresApi
import com.atomictimer.data.RustCore
import dagger.hilt.android.HiltAndroidApp
import java.io.File

@HiltAndroidApp
class AtomicTimerApp : Application() {

    override fun onCreate() {
        super.onCreate()

        // El core Rust es dueño de la base, el timer y los puntos.
        val dbPath = File(filesDir, "atomic-timer.db").absolutePath
        check(RustCore.initialize(dbPath)) {
            "No se pudo inicializar el core de Atomic Timer"
        }

        // Los canales existen desde Android 8.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            createNotificationChannels()
        }
    }

    @RequiresApi(Build.VERSION_CODES.O)
    private fun createNotificationChannels() {
        val taskChannel = NotificationChannel(
            TASK_CHANNEL_ID,
            getString(R.string.notification_channel_tasks),
            NotificationManager.IMPORTANCE_HIGH
        ).apply {
            description = getString(R.string.notification_channel_tasks_desc)
        }

        val reminderChannel = NotificationChannel(
            REMINDER_CHANNEL_ID,
            getString(R.string.notification_channel_reminders),
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply {
            description = getString(R.string.notification_channel_reminders_desc)
        }

        val pomodoroChannel = NotificationChannel(
            POMODORO_CHANNEL_ID,
            getString(R.string.notification_channel_pomodoro),
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            description = getString(R.string.notification_channel_pomodoro_desc)
        }

        val manager = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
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
