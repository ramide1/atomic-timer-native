package com.atomictimer.data.local

import androidx.room.Database
import androidx.room.RoomDatabase
import androidx.room.TypeConverters

@Database(
    entities = [
        TaskEntity::class,
        ScheduledTaskEntity::class,
        PomodoroSessionEntity::class,
        PointsTransactionEntity::class,
        RewardEntity::class
    ],
    version = 1,
    exportSchema = true
)
@TypeConverters(Converters::class)
abstract class AtomicTimerDatabase : RoomDatabase() {
    abstract fun taskDao(): TaskDao
    abstract fun scheduledTaskDao(): ScheduledTaskDao
    abstract fun pomodoroSessionDao(): PomodoroSessionDao
    abstract fun pointsTransactionDao(): PointsTransactionDao
    abstract fun rewardDao(): RewardDao
}
