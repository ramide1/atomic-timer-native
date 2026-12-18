package com.atomictimer.service

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import com.atomictimer.util.NotificationHelper
import com.atomictimer.util.TimerAlarms

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED) {
            TimerAlarms.reschedule(context)
            NotificationHelper.rescheduleAlarms(context)
        }
    }
}
