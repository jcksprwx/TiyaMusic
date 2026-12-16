package com.tiya.music.audio

import com.tiya.music.domain.EqState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlin.math.abs

class NativeDspBridgeTest {
    @Test
    fun flatDisabledEqLeavesSignalUntouched() {
        val bridge = NativeDspBridge(48000)
        bridge.update(EqState(enabled = false, preampDb = 0f, balance = 0f))
        val pcm = floatArrayOf(0.25f, -0.25f, 0.5f, -0.5f)
        val expected = pcm.copyOf()
        bridge.processInterleavedStereo(pcm)
        for (i in pcm.indices) {
            assertEquals(expected[i], pcm[i], 1e-6f)
        }
        bridge.release()
    }

    @Test
    fun limiterPreventsHardClippingWhenPreampBoosted() {
        val bridge = NativeDspBridge(48000)
        bridge.update(
            EqState(
                enabled = true,
                preampDb = 12f,
                limiterEnabled = true,
                bandsDb = EqState.BUILTIN_PRESETS.first { it.name == "Bass boost" }.gains,
            ),
        )
        val pcm = FloatArray(128) { idx -> if (idx % 2 == 0) 0.95f else -0.95f }
        bridge.processInterleavedStereo(pcm)
        for (sample in pcm) {
            assertTrue("Expected sample within [-1.0, 1.0], got $sample", abs(sample) <= 1.0f)
        }
        bridge.release()
    }

    @Test
    fun stereoBalanceAttenuatesOppositeChannel() {
        val bridge = NativeDspBridge(48000)
        bridge.update(EqState(enabled = false, balance = 1.0f, limiterEnabled = false))
        val pcm = floatArrayOf(0.6f, 0.6f, -0.4f, -0.4f)
        bridge.processInterleavedStereo(pcm)
        assertEquals(0.0f, pcm[0], 1e-6f)
        assertEquals(0.6f, pcm[1], 1e-6f)
        assertEquals(0.0f, pcm[2], 1e-6f)
        assertEquals(-0.4f, pcm[3], 1e-6f)
        bridge.release()
    }
}
