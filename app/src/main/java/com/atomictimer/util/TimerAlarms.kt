package com.atomictimer.util

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import com.atomictimer.service.TimerAlarmReceiver

/**
 * Alarmas exactas del pomodoro. El estado del timer vive en el core Rust;
 * acá solo se programa el aviso de fin de bloque.
 */
object TimerAlarms {
    private const val PREFS = "timer_alarms"
    private const val KEY_TRIGGER_AT = "trigger_at"
    private const val KEY_TITLE = "title"
    private const val KEY_BODY = "body"
    private const val REQUEST_CODE = 1001

    private fun prefs(context: Context) =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    private fun pendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, TimerAlarmReceiver::class.java)
        var flags = PendingIntent.FLAG_UPDATE_CURRENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            flags = flags or PendingIntent.FLAG_IMMUTABLE
        }
        return PendingIntent.getBroadcast(context, REQUEST_CODE, intent, flags)
    }

    /** Programa la notificación del fin del bloque actual. */
    fun schedule(context: Context, triggerAtMs: Long, title: String, body: String) {
        prefs(context).edit()
            .putLong(KEY_TRIGGER_AT, triggerAtMs)
            .putString(KEY_TITLE, title)
            .putString(KEY_BODY, body)
            .apply()
        setAlarm(context, triggerAtMs)
    }

    fun cancel(context: Context) {
        prefs(context).edit().clear().apply()
        val manager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        manager.cancel(pendingIntent(context))
    }

    /** Re-programa la alarma pendiente tras un reinicio. */
    fun reschedule(context: Context) {
        val trigger = prefs(context).getLong(KEY_TRIGGER_AT, 0L)
        if (trigger > System.currentTimeMillis()) {
            setAlarm(context, trigger)
        } else {
            prefs(context).edit().clear().apply()
        }
    }

    private fun setAlarm(context: Context, triggerAtMs: Long) {
        val manager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val pi = pendingIntent(context)
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
                !manager.canScheduleExactAlarms()
            ) {
                manager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pi)
            } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                manager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pi)
            } else {
                manager.setExact(AlarmManager.RTC_WAKEUP, triggerAtMs, pi)
            }
        } catch (_: SecurityException) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
                manager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pi)
            } else {
                manager.set(AlarmManager.RTC_WAKEUP, triggerAtMs, pi)
            }
        }
    }
}
