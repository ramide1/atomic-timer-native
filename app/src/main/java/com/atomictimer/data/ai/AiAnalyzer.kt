package com.atomictimer.data.ai

import com.atomictimer.util.AiConfig
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject

/**
 * Análisis opcional con un LLM en la nube usando un endpoint compatible con
 * OpenAI (OpenAI, Groq, OpenRouter, Ollama, etc.).
 *
 * El reporte local (calculado en Rust) se envía como contexto; la clave nunca
 * sale del dispositivo salvo hacia el endpoint configurado por el usuario.
 */
object AiAnalyzer {

    private const val SYSTEM_PROMPT =
        "Sos un coach de productividad conciso. Respondés en español, en 4 a 8 " +
            "líneas, con observaciones y acciones concretas basadas SOLO en los datos."

    private val client = OkHttpClient()

    suspend fun analyze(config: AiConfig, reportJson: String): Result<String> =
        withContext(Dispatchers.IO) {
            runCatching {
                require(config.apiKey.isNotBlank()) { "Falta la API key" }
                val messages = JSONArray().apply {
                    put(
                        JSONObject()
                            .put("role", "system")
                            .put("content", SYSTEM_PROMPT)
                    )
                    put(
                        JSONObject()
                            .put("role", "user")
                            .put(
                                "content",
                                "Reporte de productividad (JSON):\n$reportJson\n\n" +
                                    "Analizá mi rendimiento y dame recomendaciones concretas."
                            )
                    )
                }
                val payload = JSONObject()
                    .put("model", config.model)
                    .put("temperature", 0.4)
                    .put("messages", messages)

                val request = Request.Builder()
                    .url(config.endpoint.trimEnd('/') + "/chat/completions")
                    .addHeader("Authorization", "Bearer ${config.apiKey}")
                    .post(payload.toString().toRequestBody("application/json".toMediaType()))
                    .build()

                client.newCall(request).execute().use { response ->
                    val body = response.body?.string().orEmpty()
                    if (!response.isSuccessful) {
                        error("HTTP ${response.code}: ${body.take(200)}")
                    }
                    JSONObject(body)
                        .getJSONArray("choices")
                        .getJSONObject(0)
                        .getJSONObject("message")
                        .getString("content")
                }
            }
        }
}
