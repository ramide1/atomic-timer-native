package com.atomictimer

import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalContext
import com.atomictimer.ui.navigation.AtomicTimerNavHost
import com.atomictimer.ui.theme.AtomicTimerTheme
import com.atomictimer.util.LocaleHelper
import com.atomictimer.util.PreferencesManager
import dagger.hilt.android.AndroidEntryPoint
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking

@AndroidEntryPoint
class MainActivity : ComponentActivity() {
    override fun attachBaseContext(newBase: Context) {
        val language = runBlocking {
            PreferencesManager.getLanguage(newBase).first()
        }
        val localizedContext = LocaleHelper.onAttach(newBase, language)
        super.attachBaseContext(localizedContext)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        setContent {
            val context = LocalContext.current
            val themeMode by PreferencesManager.getThemeMode(context).collectAsState(initial = com.atomictimer.util.ThemeMode.SYSTEM)
            val accentColor by PreferencesManager.getAccentColor(context).collectAsState(initial = com.atomictimer.util.AccentColor.BLUE)

            AtomicTimerTheme(
                themeMode = themeMode,
                accentColor = accentColor
            ) {
                AtomicTimerNavHost()
            }
        }
    }
}
