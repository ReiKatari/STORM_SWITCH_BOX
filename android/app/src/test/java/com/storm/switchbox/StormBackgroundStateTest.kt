package com.storm.switchbox

import com.storm.switchbox.StormBackgroundService.Companion.WorkSnapshot
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class StormBackgroundStateTest {

    private val forbiddenDashes = listOf('\u2014', '\u2013', '\u2012', '\u2015')

    @Test
    fun workPredicatesReflectActiveStatesAccurately() {
        val idle = WorkSnapshot()
        assertFalse(StormBackgroundService.hasActiveWork(idle))
        assertFalse(StormBackgroundService.hasCpuWakeWork(idle))
        assertFalse(StormBackgroundService.hasNetworkWork(idle))

        val queueOnly = WorkSnapshot(queueRunning = true, queueProgressPct = 42, queueTitle = "Zelda")
        assertTrue(StormBackgroundService.hasActiveWork(queueOnly))
        assertTrue(StormBackgroundService.hasCpuWakeWork(queueOnly))
        assertFalse(StormBackgroundService.hasNetworkWork(queueOnly))

        val pausedOnly = WorkSnapshot(pausedBgCount = 1, primaryBgTitle = "Metroid")
        assertTrue(StormBackgroundService.hasActiveWork(pausedOnly))
        assertFalse(StormBackgroundService.hasCpuWakeWork(pausedOnly))
        assertFalse(StormBackgroundService.hasNetworkWork(pausedOnly))

        val runningBg = WorkSnapshot(runningBgCount = 1, primaryBgTitle = "Xenoblade")
        assertTrue(StormBackgroundService.hasActiveWork(runningBg))
        assertTrue(StormBackgroundService.hasCpuWakeWork(runningBg))
        assertTrue(StormBackgroundService.hasNetworkWork(runningBg))

        val seedingOnly = WorkSnapshot(activeSeedingCount = 2, totalSeedingCount = 3)
        assertTrue(StormBackgroundService.hasActiveWork(seedingOnly))
        assertTrue(StormBackgroundService.hasCpuWakeWork(seedingOnly))
        assertTrue(StormBackgroundService.hasNetworkWork(seedingOnly))

        val dbiOnly = WorkSnapshot(dbiRunning = true)
        assertTrue(StormBackgroundService.hasActiveWork(dbiOnly))
        assertTrue(StormBackgroundService.hasCpuWakeWork(dbiOnly))
        assertTrue(StormBackgroundService.hasNetworkWork(dbiOnly))

        val apkOnly = WorkSnapshot(apkDownloading = true, apkPct = 55, apkTitle = "8.2.17")
        assertTrue(StormBackgroundService.hasActiveWork(apkOnly))
        assertTrue(StormBackgroundService.hasCpuWakeWork(apkOnly))
        assertTrue(StormBackgroundService.hasNetworkWork(apkOnly))
    }

    @Test
    fun notificationSummaryFormatsAllModesWithoutForbiddenDashes() {
        val queueSummary = StormBackgroundService.buildNotificationSummary(
            WorkSnapshot(
                queueRunning = true,
                queueProgressPct = 67,
                queueTitle = "Mario Kart 8",
                queueStatus = "[1/2] Block NSZ (67%)"
            )
        )
        assertTrue(queueSummary.showProgress)
        assertEquals(67, queueSummary.progressPct)
        assertTrue(queueSummary.ongoing)
        assertTrue(queueSummary.showCancelAction)
        assertFalse(queueSummary.showPauseAction)

        val combinedSummary = StormBackgroundService.buildNotificationSummary(
            WorkSnapshot(
                queueRunning = true,
                queueProgressPct = 30,
                queueTitle = "Zelda",
                queueStatus = "Packing",
                runningBgCount = 1,
                primaryBgTitle = "Pikmin 4"
            )
        )
        assertTrue(combinedSummary.title.contains("(2)"))
        assertTrue(combinedSummary.showPauseAction)
        assertTrue(combinedSummary.showCancelAction)

        val multiBgSummary = StormBackgroundService.buildNotificationSummary(
            WorkSnapshot(
                runningBgCount = 2,
                pausedBgCount = 1,
                primaryBgTitle = "The Coma 2",
                primaryBgStage = "Загрузка",
                primaryBgDetail = "55%",
                primaryBgPct = 55
            )
        )
        assertTrue(multiBgSummary.title.contains("(3)"))
        assertEquals(55, multiBgSummary.progressPct)
        assertTrue(multiBgSummary.showPauseAction)
        assertFalse(multiBgSummary.showResumeAction)

        val pausedBgSummary = StormBackgroundService.buildNotificationSummary(
            WorkSnapshot(
                runningBgCount = 0,
                pausedBgCount = 1,
                primaryBgTitle = "TMNT",
                primaryBgStage = "На паузе",
                primaryBgDetail = "20%",
                primaryBgPct = 20
            )
        )
        assertFalse(pausedBgSummary.ongoing)
        assertFalse(pausedBgSummary.showPauseAction)
        assertTrue(pausedBgSummary.showResumeAction)
        assertTrue(pausedBgSummary.showCancelAction)

        val serverSummary = StormBackgroundService.buildNotificationSummary(
            WorkSnapshot(activeSeedingCount = 1, totalSeedingCount = 2, dbiRunning = true)
        )
        assertFalse(serverSummary.showProgress)
        assertTrue(serverSummary.ongoing)
        assertTrue(serverSummary.showStopServersAction)
        assertTrue(serverSummary.content.contains("DBI HTTP :8080"))

        val allTexts = listOf(queueSummary, combinedSummary, multiBgSummary, pausedBgSummary, serverSummary)
            .flatMap { listOf(it.title, it.content) }
        for (txt in allTexts) {
            for (dash in forbiddenDashes) {
                assertFalse("Forbidden dash found in: $txt", txt.contains(dash))
            }
        }
    }

    @Test
    fun notificationThrottlingPreservesStartFinishAndTransitions() {
        val fpA = "a"
        val fpB = "b"
        assertTrue(StormBackgroundService.shouldEmitNotificationUpdate(1000L, 900L, fpA, fpA, 50, forceUpdate = true))
        assertTrue(StormBackgroundService.shouldEmitNotificationUpdate(1000L, 900L, fpB, fpA, 50, forceUpdate = false))
        assertTrue(StormBackgroundService.shouldEmitNotificationUpdate(1000L, 900L, fpA, fpA, 0, forceUpdate = false))
        assertTrue(StormBackgroundService.shouldEmitNotificationUpdate(1000L, 900L, fpA, fpA, 100, forceUpdate = false))
        assertFalse(StormBackgroundService.shouldEmitNotificationUpdate(1200L, 900L, fpA, fpA, 50, forceUpdate = false))
        assertTrue(StormBackgroundService.shouldEmitNotificationUpdate(1400L, 900L, fpA, fpA, 50, forceUpdate = false))
    }
}
