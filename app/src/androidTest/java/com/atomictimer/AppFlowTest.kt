package com.atomictimer

import android.Manifest
import android.os.Build
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.rule.GrantPermissionRule
import com.atomictimer.R
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Flujo básico de la app sobre la UI real (Compose + core Rust vía JNI).
 *
 * Usa los string resources en vez de textos literales para no depender del
 * idioma configurado en el dispositivo.
 */
@RunWith(AndroidJUnit4::class)
class AppFlowTest {

    // En Android 13+ el diálogo de notificaciones taparía la UI del test.
    @get:Rule(order = 0)
    val notificationPermission: GrantPermissionRule =
        if (Build.VERSION.SDK_INT >= 33) {
            GrantPermissionRule.grant(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            GrantPermissionRule.grant()
        }

    @get:Rule(order = 1)
    val composeRule = createAndroidComposeRule<MainActivity>()

    private fun string(id: Int): String = composeRule.activity.getString(id)

    private fun clickNavTab(labelRes: Int) {
        composeRule.onAllNodesWithText(string(labelRes)).onFirst().performClick()
    }

    /** El título puede coincidir con la etiqueta de la pestaña (p. ej. Análisis). */
    private fun assertTitle(titleRes: Int) {
        composeRule.onAllNodesWithText(string(titleRes)).onFirst().assertIsDisplayed()
    }

    @Test
    fun navegaPorTodasLasPestanas() {
        clickNavTab(R.string.nav_tasks)
        assertTitle(R.string.tasks_title)

        clickNavTab(R.string.nav_points)
        assertTitle(R.string.points_title)

        clickNavTab(R.string.nav_analysis)
        assertTitle(R.string.analysis_title)

        clickNavTab(R.string.nav_settings)
        assertTitle(R.string.settings_title)

        clickNavTab(R.string.nav_calendar)
        assertTitle(R.string.calendar_title)
    }

    @Test
    fun creaTareaYLaMuestraEnLaLista() {
        val name = "Tarea de prueba ${System.currentTimeMillis()}"

        clickNavTab(R.string.nav_tasks)
        composeRule.onNodeWithContentDescription(string(R.string.tasks_add_desc)).performClick()

        composeRule.onNodeWithText(string(R.string.tasks_name)).performTextInput(name)
        composeRule.onNodeWithText(string(R.string.tasks_create)).performScrollTo().performClick()

        // El guardado y la recarga de la lista pasan por el core Rust (asíncrono).
        composeRule.waitUntil(timeoutMillis = 10_000) {
            composeRule.onAllNodesWithText(name).fetchSemanticsNodes().isNotEmpty()
        }
        composeRule.onNodeWithText(name).assertIsDisplayed()
    }
}
