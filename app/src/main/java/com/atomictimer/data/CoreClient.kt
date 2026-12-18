package com.atomictimer.data

import com.atomictimer.domain.model.PointsTransaction
import com.atomictimer.domain.model.ScheduledTask
import com.atomictimer.domain.model.Task
import com.atomictimer.domain.model.TransactionType
import org.json.JSONArray
import org.json.JSONObject

/** Snapshot del timer devuelto por el core. */
data class TimerSnapshot(
    val phase: String,
    val state: String,
    val workMinutes: Int,
    val breakMinutes: Int,
    val remainingMs: Long,
    val totalMs: Long,
    val completedPomodoros: Int,
    val totalWorkMs: Long,
    val totalBreakMs: Long,
    val progress: Float
) {
    val isRunning: Boolean get() = state == "running"
    val isBreak: Boolean get() = phase == "break"
}

/** Resultado de una operación del timer. */
data class TimerUpdate(
    val pointsAwarded: Int,
    val events: List<String>,
    val snapshot: TimerSnapshot
) {
    fun hasEvent(type: String): Boolean = events.any { it == type }
}

/**
 * Fachada tipada sobre [RustCore]: convierte modelos a JSON y de vuelta.
 *
 * Las llamadas son locales (SQLite del dispositivo) y rápidas; igual conviene
 * invocarlas desde corrutinas en la capa de repositorios.
 */
object CoreClient {

    // ── Llamadas genéricas ─────────────────────────────────────

    private fun data(method: String, args: JSONObject = JSONObject()): Any? {
        val response = JSONObject(RustCore.call(method, args.toString()))
        if (!response.optBoolean("ok")) {
            throw IllegalStateException(
                response.optString("error", "Error desconocido del core")
            )
        }
        return response.opt("data").takeUnless { it == null || it == JSONObject.NULL }
    }

    private fun obj(method: String, args: JSONObject = JSONObject()): JSONObject? =
        data(method, args) as? JSONObject

    private fun array(method: String, args: JSONObject = JSONObject()): JSONArray =
        data(method, args) as? JSONArray ?: JSONArray()

    private fun long(method: String, args: JSONObject = JSONObject()): Long =
        (data(method, args) as Number).toLong()

    private fun bool(method: String, args: JSONObject = JSONObject()): Boolean =
        data(method, args) as Boolean

    private fun unit(method: String, args: JSONObject = JSONObject()) {
        data(method, args)
    }

    private fun args(vararg pairs: Pair<String, Any?>): JSONObject = JSONObject().apply {
        for ((key, value) in pairs) put(key, value ?: JSONObject.NULL)
    }

    private inline fun <T> JSONArray.mapItems(map: (JSONObject) -> T): List<T> =
        (0 until length()).map { map(getJSONObject(it)) }

    // ── Tareas ────────────────────────────────────────────────

    fun listActiveTasks(): List<Task> =
        array("tasks.list_active").mapItems(::taskFrom)

    fun getTask(id: Long): Task? =
        obj("tasks.get", args("id" to id))?.let(::taskFrom)

    fun insertTask(task: Task): Long =
        long("tasks.insert", args("task" to taskToJson(task)))

    fun updateTask(task: Task) =
        unit("tasks.update", args("task" to taskToJson(task)))

    fun deactivateTask(id: Long) =
        unit("tasks.deactivate", args("id" to id))

    // ── Tareas programadas ────────────────────────────────────

    fun listScheduledByDate(date: Long): List<ScheduledTask> =
        array("scheduled.list_by_date", args("date" to date)).mapItems(::scheduledFrom)

    fun listScheduledBetween(start: Long, end: Long): List<ScheduledTask> =
        array("scheduled.list_between", args("start" to start, "end" to end))
            .mapItems(::scheduledFrom)

    fun getScheduled(id: Long): ScheduledTask? =
        obj("scheduled.get", args("id" to id))?.let(::scheduledFrom)

    fun insertScheduled(scheduled: ScheduledTask): Long =
        long("scheduled.insert", args("scheduled" to scheduledToJson(scheduled)))

    fun deleteScheduled(id: Long) =
        unit("scheduled.delete", args("id" to id))

    fun completeScheduled(id: Long, actualStartMs: Long, actualEndMs: Long, points: Int) =
        unit(
            "scheduled.complete",
            args(
                "id" to id,
                "actual_start_ms" to actualStartMs,
                "actual_end_ms" to actualEndMs,
                "points_earned" to points
            )
        )

    fun skipScheduled(id: Long) =
        unit("scheduled.skip", args("id" to id))

    // ── Puntos ───────────────────────────────────────────────

    fun listPointsTransactions(): List<PointsTransaction> =
        array("points.list_all").mapItems(::pointsFrom)

    fun insertPointsTransaction(transaction: PointsTransaction): Long =
        long("points.insert", args("transaction" to pointsToJson(transaction)))

    fun totalPoints(): Long = long("points.total")

    // ── Análisis ────────────────────────────────────────────

    fun analysisLocal(start: Long, end: Long, utcOffsetMinutes: Int): JSONObject =
        obj(
            "analysis.local",
            args("start" to start, "end" to end, "utc_offset_minutes" to utcOffsetMinutes)
        )!!

    // ── Timer ────────────────────────────────────────────────

    fun timerStartForScheduled(scheduledTaskId: Long): TimerSnapshot =
        snapshotFrom(obj("timer.start_for_scheduled", args("scheduled_task_id" to scheduledTaskId))!!)

    fun timerRestore(): TimerUpdate? =
        obj("timer.restore")?.let(::updateFrom)

    fun timerTick(): TimerUpdate = update("timer.tick")

    fun timerPause(): TimerUpdate = update("timer.pause")

    fun timerResume(): TimerUpdate = update("timer.resume")

    fun timerStartCountdown(): TimerUpdate = update("timer.start_countdown")

    fun timerStartBreak(): TimerUpdate = update("timer.start_break")

    fun timerSkipBreak(): TimerUpdate = update("timer.skip_break")

    fun timerReset(): TimerUpdate = update("timer.reset")

    fun timerFinish(): Long? {
        val value = data("timer.finish")
        return (value as? Number)?.toLong()
    }

    fun timerSetWorkMinutes(minutes: Int): Boolean =
        bool("timer.set_work_minutes", args("minutes" to minutes))

    fun timerSetBreakMinutes(minutes: Int): Boolean =
        bool("timer.set_break_minutes", args("minutes" to minutes))

    fun timerScheduledTaskId(): Long? {
        val value = data("timer.scheduled_task_id")
        return (value as? Number)?.toLong()
    }

    fun timerSnapshot(): TimerSnapshot? =
        obj("timer.snapshot")?.let(::snapshotFrom)

    private fun update(method: String): TimerUpdate =
        updateFrom(obj(method)!!)

    // ── Mapeos JSON ↔ dominio ────────────────────────────────

    private fun taskToJson(task: Task): JSONObject = JSONObject().apply {
        put("id", task.id.takeIf { it > 0 } ?: JSONObject.NULL)
        put("name", task.name)
        put("description", task.description)
        put("category", task.category)
        put("color_hex", task.colorHex)
        put("emoji", task.emoji)
        put("pomodoro_work_minutes", task.pomodoroWorkMinutes)
        put("pomodoro_break_minutes", task.pomodoroBreakMinutes)
        put("base_points", task.basePoints)
        put("difficulty", task.difficulty.toDouble())
        put("is_active", task.isActive)
        put("created_at", task.createdAt)
        put("updated_at", task.updatedAt)
    }

    private fun taskFrom(json: JSONObject): Task = Task(
        id = json.optLong("id"),
        name = json.optString("name"),
        description = json.optString("description"),
        category = json.optString("category"),
        colorHex = json.optString("color_hex", "#FF6D3A"),
        emoji = json.optString("emoji"),
        pomodoroWorkMinutes = json.optInt("pomodoro_work_minutes", 25),
        pomodoroBreakMinutes = json.optInt("pomodoro_break_minutes", 5),
        basePoints = json.optInt("base_points", 10),
        difficulty = json.optDouble("difficulty", 1.0).toFloat(),
        isActive = json.optBoolean("is_active", true),
        createdAt = json.optLong("created_at"),
        updatedAt = json.optLong("updated_at")
    )

    private fun scheduledToJson(scheduled: ScheduledTask): JSONObject = JSONObject().apply {
        put("id", scheduled.id.takeIf { it > 0 } ?: JSONObject.NULL)
        put("task_id", scheduled.taskId)
        put("scheduled_date", scheduled.scheduledDate)
        put("start_hour", scheduled.startHour)
        put("start_minute", scheduled.startMinute)
        put("end_hour", scheduled.endHour)
        put("end_minute", scheduled.endMinute)
        put("is_completed", scheduled.isCompleted)
        put("is_skipped", scheduled.isSkipped)
        put("actual_start_ms", scheduled.actualStartMs ?: JSONObject.NULL)
        put("actual_end_ms", scheduled.actualEndMs ?: JSONObject.NULL)
        put("points_earned", scheduled.pointsEarned)
        put("created_at", scheduled.createdAt)
    }

    private fun scheduledFrom(json: JSONObject): ScheduledTask = ScheduledTask(
        id = json.optLong("id"),
        taskId = json.optLong("task_id"),
        task = null,
        scheduledDate = json.optLong("scheduled_date"),
        startHour = json.optInt("start_hour"),
        startMinute = json.optInt("start_minute"),
        endHour = json.optInt("end_hour"),
        endMinute = json.optInt("end_minute"),
        isCompleted = json.optBoolean("is_completed"),
        isSkipped = json.optBoolean("is_skipped"),
        actualStartMs = if (json.isNull("actual_start_ms")) null else json.optLong("actual_start_ms"),
        actualEndMs = if (json.isNull("actual_end_ms")) null else json.optLong("actual_end_ms"),
        pointsEarned = json.optInt("points_earned"),
        createdAt = json.optLong("created_at")
    )

    private fun pointsToJson(transaction: PointsTransaction): JSONObject = JSONObject().apply {
        put("id", transaction.id.takeIf { it > 0 } ?: JSONObject.NULL)
        put("amount", transaction.amount)
        put("kind", transaction.type.name.lowercase())
        put("description", transaction.description)
        put("related_task_id", transaction.relatedTaskId ?: JSONObject.NULL)
        put("related_scheduled_task_id", transaction.relatedScheduledTaskId ?: JSONObject.NULL)
        put("created_at", transaction.createdAt)
    }

    private fun pointsFrom(json: JSONObject): PointsTransaction = PointsTransaction(
        id = json.optLong("id"),
        amount = json.optInt("amount"),
        type = TransactionType.valueOf(
            json.optString("kind", "earned").uppercase()
        ),
        description = json.optString("description"),
        relatedTaskId = if (json.isNull("related_task_id")) null else json.optLong("related_task_id"),
        relatedScheduledTaskId = if (json.isNull("related_scheduled_task_id")) null else json.optLong("related_scheduled_task_id"),
        createdAt = json.optLong("created_at")
    )

    private fun snapshotFrom(json: JSONObject): TimerSnapshot = TimerSnapshot(
        phase = json.optString("phase", "work"),
        state = json.optString("state", "idle"),
        workMinutes = json.optInt("work_minutes", 25),
        breakMinutes = json.optInt("break_minutes", 5),
        remainingMs = json.optLong("remaining_ms"),
        totalMs = json.optLong("total_ms"),
        completedPomodoros = json.optInt("completed_pomodoros"),
        totalWorkMs = json.optLong("total_work_ms"),
        totalBreakMs = json.optLong("total_break_ms"),
        progress = json.optDouble("progress", 0.0).toFloat()
    )

    private fun updateFrom(json: JSONObject): TimerUpdate = TimerUpdate(
        pointsAwarded = json.optInt("points_awarded"),
        events = json.optJSONArray("events")?.let { events ->
            (0 until events.length()).map { events.getJSONObject(it).optString("type") }
        } ?: emptyList(),
        snapshot = snapshotFrom(json.getJSONObject("snapshot"))
    )
}
