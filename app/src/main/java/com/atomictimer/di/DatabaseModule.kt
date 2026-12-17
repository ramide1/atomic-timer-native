package com.atomictimer.di

import android.content.Context
import androidx.room.Room
import com.atomictimer.data.local.AtomicTimerDatabase
import com.atomictimer.data.local.PointsTransactionDao
import com.atomictimer.data.local.PomodoroSessionDao
import com.atomictimer.data.local.RewardDao
import com.atomictimer.data.local.ScheduledTaskDao
import com.atomictimer.data.local.TaskDao
import dagger.Module
import dagger.Provides
import dagger.hilt.InstallIn
import dagger.hilt.android.qualifiers.ApplicationContext
import dagger.hilt.components.SingletonComponent
import javax.inject.Singleton

@Module
@InstallIn(SingletonComponent::class)
object DatabaseModule {

    @Provides
    @Singleton
    fun provideDatabase(@ApplicationContext context: Context): AtomicTimerDatabase {
        return Room.databaseBuilder(
            context,
            AtomicTimerDatabase::class.java,
            "atomic_timer_database"
        )
            .fallbackToDestructiveMigration()
            .build()
    }

    @Provides
    fun provideTaskDao(database: AtomicTimerDatabase): TaskDao {
        return database.taskDao()
    }

    @Provides
    fun provideScheduledTaskDao(database: AtomicTimerDatabase): ScheduledTaskDao {
        return database.scheduledTaskDao()
    }

    @Provides
    fun providePomodoroSessionDao(database: AtomicTimerDatabase): PomodoroSessionDao {
        return database.pomodoroSessionDao()
    }

    @Provides
    fun providePointsTransactionDao(database: AtomicTimerDatabase): PointsTransactionDao {
        return database.pointsTransactionDao()
    }

    @Provides
    fun provideRewardDao(database: AtomicTimerDatabase): RewardDao {
        return database.rewardDao()
    }
}
