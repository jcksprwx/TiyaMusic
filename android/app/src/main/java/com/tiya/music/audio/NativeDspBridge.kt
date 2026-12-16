package com.tiya.music.audio

import com.tiya.music.domain.EqState
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.pow
import kotlin.math.sign
import kotlin.math.sin

class NativeDspBridge(sampleRateHz: Int) {
    private val sr = sampleRateHz.coerceAtLeast(8000).toDouble()
    private var nativePtr: Long = 0L

    private var enabled = false
    private var preampLinear = 1.0f
    private var balance = 0.0f
    private var limiter = true
    private val gains = FloatArray(10)
    private val coefs = Array(10) { Coefs() }
    private val states = Array(10) { Array(2) { BiquadState() } }

    init {
        if (nativeLoaded) {
            nativePtr = runCatching { nativeCreate(sampleRateHz) }.getOrDefault(0L)
        }
    }

    fun update(eq: EqState) {
        enabled = eq.enabled
        preampLinear = 10.0f.pow(eq.preampDb.coerceIn(-12f, 12f) / 20f)
        balance = eq.balance.coerceIn(-1f, 1f)
        limiter = eq.limiterEnabled
        val arr = FloatArray(10) { i -> eq.bandsDb.getOrElse(i) { 0f }.coerceIn(-12f, 12f) }
        for (i in 0 until 10) {
            if (abs(gains[i] - arr[i]) > 1e-4f) {
                gains[i] = arr[i]
                coefs[i] = peakingEq(EqState.BAND_FREQUENCIES_HZ[i].toDouble(), sr, arr[i].toDouble())
            }
        }
        if (nativePtr != 0L) {
            nativeUpdate(nativePtr, enabled, eq.preampDb, eq.balance, eq.limiterEnabled, arr)
        }
    }

    fun processInterleavedStereo(pcm: FloatArray) {
        if (nativePtr != 0L) {
            nativeProcessStereo(nativePtr, pcm)
            return
        }
        if (!enabled && abs(balance) < 1e-4f) return
        val leftGain = if (balance > 0f) 1f - balance else 1f
        val rightGain = if (balance < 0f) 1f + balance else 1f
        var i = 0
        while (i + 1 < pcm.size) {
            var l = pcm[i].toDouble()
            var r = pcm[i + 1].toDouble()
            if (enabled) {
                l *= preampLinear
                r *= preampLinear
                for (b in 0 until 10) {
                    l = states[b][0].process(l, coefs[b])
                    r = states[b][1].process(r, coefs[b])
                }
            }
            var outL = l.toFloat() * leftGain
            var outR = r.toFloat() * rightGain
            if (limiter) {
                outL = softLimit(outL)
                outR = softLimit(outR)
            }
            pcm[i] = outL
            pcm[i + 1] = outR
            i += 2
        }
    }

    fun release() {
        if (nativePtr != 0L) {
            nativeDestroy(nativePtr)
            nativePtr = 0L
        }
    }

    private data class Coefs(
        val b0: Double = 1.0,
        val b1: Double = 0.0,
        val b2: Double = 0.0,
        val a1: Double = 0.0,
        val a2: Double = 0.0,
    )

    private class BiquadState {
        var z1 = 0.0
        var z2 = 0.0
        fun process(x: Double, c: Coefs): Double {
            val y = c.b0 * x + z1
            z1 = c.b1 * x - c.a1 * y + z2
            z2 = c.b2 * x - c.a2 * y
            return y
        }
    }

    private fun peakingEq(freq: Double, sampleRate: Double, dbGain: Double): Coefs {
        if (abs(dbGain) < 1e-4 || freq >= sampleRate * 0.49) return Coefs()
        val a = 10.0.pow(dbGain / 40.0)
        val w0 = 2.0 * PI * freq / sampleRate
        val alpha = sin(w0) / 2.0 // Q = 1.0
        val cosW0 = cos(w0)
        val b0 = 1.0 + alpha * a
        val b1 = -2.0 * cosW0
        val b2 = 1.0 - alpha * a
        val a0 = 1.0 + alpha / a
        val a1 = -2.0 * cosW0
        val a2 = 1.0 - alpha / a
        return Coefs(b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0)
    }

    private fun softLimit(x: Float): Float {
        val absX = abs(x)
        if (absX <= 0.95f) return x
        val excess = absX - 0.95f
        val compressed = 0.95f + excess / (1.0f + excess * 20.0f)
        return compressed.coerceAtMost(0.999f) * sign(x)
    }

    private external fun nativeCreate(sampleRate: Int): Long
    private external fun nativeUpdate(ptr: Long, enabled: Boolean, preampDb: Float, balance: Float, limiter: Boolean, gains: FloatArray)
    private external fun nativeProcessStereo(ptr: Long, pcm: FloatArray)
    private external fun nativeDestroy(ptr: Long)

    companion object {
        val nativeLoaded: Boolean = runCatching {
            System.loadLibrary("tiya_audio_engine")
            true
        }.getOrDefault(false)
    }
}
