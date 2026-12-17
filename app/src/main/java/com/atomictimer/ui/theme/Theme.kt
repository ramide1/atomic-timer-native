package com.atomictimer.ui.theme

import android.app.Activity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import com.atomictimer.util.AccentColor
import com.atomictimer.util.ThemeMode

private fun getLightScheme(accentColor: AccentColor) = when (accentColor) {
    AccentColor.BLUE -> lightColorScheme(
        primary = Color(0xFF2196F3),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFD6E4FF),
        onPrimaryContainer = Color(0xFF001C3A),
        secondary = Color(0xFF545F71),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFD8E3F8),
        onSecondaryContainer = Color(0xFF111C2B),
        tertiary = Color(0xFF4CAF50),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFDFBFF),
        onBackground = Color(0xFF1A1C1E),
        surface = Color(0xFFFDFBFF),
        onSurface = Color(0xFF1A1C1E),
        surfaceVariant = Color(0xFFE0E3EB),
        onSurfaceVariant = Color(0xFF44474E)
    )
    AccentColor.ORANGE -> lightColorScheme(
        primary = Color(0xFFFF6D3A),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFFFDBC8),
        onPrimaryContainer = Color(0xFF3A0E00),
        secondary = Color(0xFF77574B),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFFFDBC8),
        onSecondaryContainer = Color(0xFF2C1500),
        tertiary = Color(0xFF4CAF50),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFFFBFF),
        onBackground = Color(0xFF201A17),
        surface = Color(0xFFFFFBFF),
        onSurface = Color(0xFF201A17),
        surfaceVariant = Color(0xFFF4DED3),
        onSurfaceVariant = Color(0xFF52443B)
    )
    AccentColor.GREEN -> lightColorScheme(
        primary = Color(0xFF4CAF50),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFC8E6C9),
        onPrimaryContainer = Color(0xFF0A3A0E),
        secondary = Color(0xFF546E5A),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFD7E8D0),
        onSecondaryContainer = Color(0xFF121F16),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFDFDF5),
        onBackground = Color(0xFF1A1C18),
        surface = Color(0xFFFDFDF5),
        onSurface = Color(0xFF1A1C18),
        surfaceVariant = Color(0xFFDDE5D9),
        onSurfaceVariant = Color(0xFF414941)
    )
    AccentColor.PURPLE -> lightColorScheme(
        primary = Color(0xFF9C27B0),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFE9DDFF),
        onPrimaryContainer = Color(0xFF22005D),
        secondary = Color(0xFF665A6E),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFEDDEFF),
        onSecondaryContainer = Color(0xFF211830),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFFFBFF),
        onBackground = Color(0xFF1D1B20),
        surface = Color(0xFFFFFBFF),
        onSurface = Color(0xFF1D1B20),
        surfaceVariant = Color(0xFFE7E0EC),
        onSurfaceVariant = Color(0xFF49454E)
    )
    AccentColor.RED -> lightColorScheme(
        primary = Color(0xFFF44336),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFFFCDD2),
        onPrimaryContainer = Color(0xFF3A0A00),
        secondary = Color(0xFF7D5655),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFFFDAD9),
        onSecondaryContainer = Color(0xFF2C1515),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFFFBFF),
        onBackground = Color(0xFF201A1A),
        surface = Color(0xFFFFFBFF),
        onSurface = Color(0xFF201A1A),
        surfaceVariant = Color(0xFFF5DDDD),
        onSurfaceVariant = Color(0xFF534343)
    )
    AccentColor.TEAL -> lightColorScheme(
        primary = Color(0xFF009688),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFB2DFDB),
        onPrimaryContainer = Color(0xFF00251E),
        secondary = Color(0xFF4A6562),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFCCE8E4),
        onSecondaryContainer = Color(0xFF051F1C),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFF4FBF8),
        onBackground = Color(0xFF161D1B),
        surface = Color(0xFFF4FBF8),
        onSurface = Color(0xFF161D1B),
        surfaceVariant = Color(0xFFDAE5E1),
        onSurfaceVariant = Color(0xFF3F4946)
    )
    AccentColor.PINK -> lightColorScheme(
        primary = Color(0xFFE91E63),
        onPrimary = Color.White,
        primaryContainer = Color(0xFFFFD9E2),
        onPrimaryContainer = Color(0xFF3E001E),
        secondary = Color(0xFF76565B),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFFFD9E2),
        onSecondaryContainer = Color(0xFF2C1519),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFFFBFF),
        onBackground = Color(0xFF201A1C),
        surface = Color(0xFFFFFBFF),
        onSurface = Color(0xFF201A1C),
        surfaceVariant = Color(0xFFF3DDE1),
        onSurfaceVariant = Color(0xFF524346)
    )
    AccentColor.AMBER -> lightColorScheme(
        primary = Color(0xFFFFC107),
        onPrimary = Color(0xFF261A00),
        primaryContainer = Color(0xFFFFDEA1),
        onPrimaryContainer = Color(0xFF261A00),
        secondary = Color(0xFF6E5C3F),
        onSecondary = Color.White,
        secondaryContainer = Color(0xFFF8E0BB),
        onSecondaryContainer = Color(0xFF271904),
        tertiary = Color(0xFF2196F3),
        onTertiary = Color.White,
        error = Color(0xFFD32F2F),
        background = Color(0xFFFFFBFF),
        onBackground = Color(0xFF1E1B16),
        surface = Color(0xFFFFFBFF),
        onSurface = Color(0xFF1E1B16),
        surfaceVariant = Color(0xFFEDE1CF),
        onSurfaceVariant = Color(0xFF4D4639)
    )
}

private fun getDarkScheme(accentColor: AccentColor) = when (accentColor) {
    AccentColor.BLUE -> darkColorScheme(
        primary = Color(0xFF90CAF9),
        onPrimary = Color(0xFF00315C),
        primaryContainer = Color(0xFF004A82),
        onPrimaryContainer = Color(0xFFD6E4FF),
        secondary = Color(0xFFBCC7DB),
        onSecondary = Color(0xFF263141),
        secondaryContainer = Color(0xFF3C4758),
        onSecondaryContainer = Color(0xFFD8E3F8),
        tertiary = Color(0xFFA5D6A7),
        onTertiary = Color(0xFF0A3A0E),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF1A1C1E),
        onBackground = Color(0xFFE2E2E6),
        surface = Color(0xFF1A1C1E),
        onSurface = Color(0xFFE2E2E6),
        surfaceVariant = Color(0xFF44474E),
        onSurfaceVariant = Color(0xFFC4C6D0)
    )
    AccentColor.ORANGE -> darkColorScheme(
        primary = Color(0xFFFFB599),
        onPrimary = Color(0xFF5C1A00),
        primaryContainer = Color(0xFF7E3000),
        onPrimaryContainer = Color(0xFFFFDBC8),
        secondary = Color(0xFFE7BDB0),
        onSecondary = Color(0xFF442A20),
        secondaryContainer = Color(0xFF5D4037),
        onSecondaryContainer = Color(0xFFFFDBC8),
        tertiary = Color(0xFFA5D6A7),
        onTertiary = Color(0xFF0A3A0E),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF201A17),
        onBackground = Color(0xFFECE0DA),
        surface = Color(0xFF201A17),
        onSurface = Color(0xFFECE0DA),
        surfaceVariant = Color(0xFF52443B),
        onSurfaceVariant = Color(0xFFD8C2B4)
    )
    AccentColor.GREEN -> darkColorScheme(
        primary = Color(0xFFA5D6A7),
        onPrimary = Color(0xFF0A3A0E),
        primaryContainer = Color(0xFF1B5E20),
        onPrimaryContainer = Color(0xFFC8E6C9),
        secondary = Color(0xFFBCCCB4),
        onSecondary = Color(0xFF263529),
        secondaryContainer = Color(0xFF3D4F43),
        onSecondaryContainer = Color(0xFFD7E8D0),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF1A1C18),
        onBackground = Color(0xFFE2E3DD),
        surface = Color(0xFF1A1C18),
        onSurface = Color(0xFFE2E3DD),
        surfaceVariant = Color(0xFF414941),
        onSurfaceVariant = Color(0xFFC1C9BE)
    )
    AccentColor.PURPLE -> darkColorScheme(
        primary = Color(0xFFCFBCFF),
        onPrimary = Color(0xFF381E72),
        primaryContainer = Color(0xFF4F378A),
        onPrimaryContainer = Color(0xFFE9DDFF),
        secondary = Color(0xFFD1C1DA),
        onSecondary = Color(0xFF372B42),
        secondaryContainer = Color(0xFF4E4259),
        onSecondaryContainer = Color(0xFFEDDEFF),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF1D1B20),
        onBackground = Color(0xFFE6E0E9),
        surface = Color(0xFF1D1B20),
        onSurface = Color(0xFFE6E0E9),
        surfaceVariant = Color(0xFF49454E),
        onSurfaceVariant = Color(0xFFCAC4CF)
    )
    AccentColor.RED -> darkColorScheme(
        primary = Color(0xFFFFB4AB),
        onPrimary = Color(0xFF690005),
        primaryContainer = Color(0xFF93000A),
        onPrimaryContainer = Color(0xFFFFDAD6),
        secondary = Color(0xFFECBDBA),
        onSecondary = Color(0xFF44292A),
        secondaryContainer = Color(0xFF5D3F3F),
        onSecondaryContainer = Color(0xFFFFDAD9),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF201A1A),
        onBackground = Color(0xFFEDE0E0),
        surface = Color(0xFF201A1A),
        onSurface = Color(0xFFEDE0E0),
        surfaceVariant = Color(0xFF534343),
        onSurfaceVariant = Color(0xFFD8C2C2)
    )
    AccentColor.TEAL -> darkColorScheme(
        primary = Color(0xFF96D0CA),
        onPrimary = Color(0xFF003730),
        primaryContainer = Color(0xFF005046),
        onPrimaryContainer = Color(0xFFB2DFDB),
        secondary = Color(0xFFB1CCC9),
        onSecondary = Color(0xFF1C3532),
        secondaryContainer = Color(0xFF334B49),
        onSecondaryContainer = Color(0xFFCCE8E4),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF161D1B),
        onBackground = Color(0xFFDAE5E1),
        surface = Color(0xFF161D1B),
        onSurface = Color(0xFFDAE5E1),
        surfaceVariant = Color(0xFF3F4946),
        onSurfaceVariant = Color(0xFFBFD0CC)
    )
    AccentColor.PINK -> darkColorScheme(
        primary = Color(0xFFFFB1C8),
        onPrimary = Color(0xFF5E1036),
        primaryContainer = Color(0xFF7D2F50),
        onPrimaryContainer = Color(0xFFFFD9E2),
        secondary = Color(0xFFE6BDC2),
        onSecondary = Color(0xFF42292D),
        secondaryContainer = Color(0xFF5B3F43),
        onSecondaryContainer = Color(0xFFFFD9E2),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF201A1C),
        onBackground = Color(0xFFEDE0E2),
        surface = Color(0xFF201A1C),
        onSurface = Color(0xFFEDE0E2),
        surfaceVariant = Color(0xFF524346),
        onSurfaceVariant = Color(0xFFD8C2C5)
    )
    AccentColor.AMBER -> darkColorScheme(
        primary = Color(0xFFFFBE2E),
        onPrimary = Color(0xFF3F2D00),
        primaryContainer = Color(0xFF5C4200),
        onPrimaryContainer = Color(0xFFFFDEA1),
        secondary = Color(0xFFDBC4A0),
        onSecondary = Color(0xFF3E2D15),
        secondaryContainer = Color(0xFF56432A),
        onSecondaryContainer = Color(0xFFF8E0BB),
        tertiary = Color(0xFF90CAF9),
        onTertiary = Color(0xFF001C3A),
        error = Color(0xFFFFB4AB),
        background = Color(0xFF1E1B16),
        onBackground = Color(0xFFE8E2D9),
        surface = Color(0xFF1E1B16),
        onSurface = Color(0xFFE8E2D9),
        surfaceVariant = Color(0xFF4D4639),
        onSurfaceVariant = Color(0xFFD0C5B4)
    )
}

@Composable
fun getColorScheme(
    themeMode: ThemeMode,
    accentColor: AccentColor,
    darkTheme: Boolean = isSystemInDarkTheme()
): androidx.compose.material3.ColorScheme {
    val isDark = when (themeMode) {
        ThemeMode.SYSTEM -> darkTheme
        ThemeMode.LIGHT -> false
        ThemeMode.DARK -> true
    }

    return if (isDark) getDarkScheme(accentColor) else getLightScheme(accentColor)
}

@Composable
fun AtomicTimerTheme(
    themeMode: ThemeMode = ThemeMode.SYSTEM,
    accentColor: AccentColor = AccentColor.BLUE,
    content: @Composable () -> Unit
) {
    val darkTheme = isSystemInDarkTheme()
    val colorScheme = getColorScheme(themeMode, accentColor, darkTheme)

    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as Activity).window
            window.statusBarColor = colorScheme.primary.toArgb()
            WindowCompat.getInsetsController(window, view).isAppearanceLightStatusBars = !darkTheme
        }
    }

    MaterialTheme(
        colorScheme = colorScheme,
        typography = Typography,
        content = content
    )
}
