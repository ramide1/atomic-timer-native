package com.atomictimer.util

import android.content.Context
import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

val Context.dataStore: DataStore<Preferences> by preferencesDataStore(name = "settings")

enum class ThemeMode {
    SYSTEM, LIGHT, DARK
}

enum class AccentColor(val hex: Long) {
    BLUE(0xFF2196F3),
    ORANGE(0xFFFF6D3A),
    GREEN(0xFF4CAF50),
    PURPLE(0xFF9C27B0),
    RED(0xFFF44336),
    TEAL(0xFF009688),
    PINK(0xFFE91E63),
    AMBER(0xFFFFC107)
}

object PreferencesManager {
    private val THEME_MODE_KEY = intPreferencesKey("theme_mode")
    private val ACCENT_COLOR_KEY = intPreferencesKey("accent_color")
    private val LANGUAGE_KEY = stringPreferencesKey("language")

    fun getThemeMode(context: Context): Flow<ThemeMode> {
        return context.dataStore.data.map { preferences ->
            val ordinal = preferences[THEME_MODE_KEY] ?: ThemeMode.SYSTEM.ordinal
            ThemeMode.entries.getOrNull(ordinal) ?: ThemeMode.SYSTEM
        }
    }

    suspend fun setThemeMode(context: Context, mode: ThemeMode) {
        context.dataStore.edit { preferences ->
            preferences[THEME_MODE_KEY] = mode.ordinal
        }
    }

    fun getAccentColor(context: Context): Flow<AccentColor> {
        return context.dataStore.data.map { preferences ->
            val ordinal = preferences[ACCENT_COLOR_KEY] ?: AccentColor.BLUE.ordinal
            AccentColor.entries.getOrNull(ordinal) ?: AccentColor.BLUE
        }
    }

    suspend fun setAccentColor(context: Context, color: AccentColor) {
        context.dataStore.edit { preferences ->
            preferences[ACCENT_COLOR_KEY] = color.ordinal
        }
    }

    fun getLanguage(context: Context): Flow<String> {
        return context.dataStore.data.map { preferences ->
            preferences[LANGUAGE_KEY] ?: "system"
        }
    }

    suspend fun setLanguage(context: Context, language: String) {
        context.dataStore.edit { preferences ->
            preferences[LANGUAGE_KEY] = language
        }
    }
}
