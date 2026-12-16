package com.tiya.music.audio

import androidx.media3.common.C
import androidx.media3.common.audio.AudioProcessor
import androidx.media3.common.util.UnstableApi
import com.tiya.music.domain.EqState
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.nio.ByteBuffer
import java.nio.ByteOrder
import javax.inject.Inject
import javax.inject.Singleton
import kotlin.math.abs

@UnstableApi
@Singleton
class TiyaAudioProcessor @Inject constructor() : AudioProcessor {
    private var inputFormat = AudioProcessor.AudioFormat.NOT_SET
    private var outputFormat = AudioProcessor.AudioFormat.NOT_SET
    private var outputBuffer = AudioProcessor.EMPTY_BUFFER
    private var inputEnded = false

    private var bridge: NativeDspBridge? = null
    @Volatile
    private var currentEq = EqState()

    private val _spectrumBands = MutableStateFlow(FloatArray(24))
    val spectrumBands: StateFlow<FloatArray> = _spectrumBands.asStateFlow()

    private val _rmsLevel = MutableStateFlow(0f)
    val rmsLevel: StateFlow<Float> = _rmsLevel.asStateFlow()

    fun updateEq(eq: EqState) {
        currentEq = eq
        bridge?.update(eq)
    }

    override fun configure(inputAudioFormat: AudioProcessor.AudioFormat): AudioProcessor.AudioFormat {
        if (inputAudioFormat.channelCount != 2) {
            inputFormat = AudioProcessor.AudioFormat.NOT_SET
            outputFormat = AudioProcessor.AudioFormat.NOT_SET
            return AudioProcessor.AudioFormat.NOT_SET
        }
        val supported = inputAudioFormat.encoding == C.ENCODING_PCM_16BIT ||
            inputAudioFormat.encoding == C.ENCODING_PCM_FLOAT
        if (!supported) {
            return AudioProcessor.AudioFormat.NOT_SET
        }
        inputFormat = inputAudioFormat
        outputFormat = inputAudioFormat
        bridge?.release()
        bridge = NativeDspBridge(inputAudioFormat.sampleRate).apply { update(currentEq) }
        return outputFormat
    }

    override fun isActive(): Boolean = outputFormat != AudioProcessor.AudioFormat.NOT_SET

    override fun queueInput(inputBuffer: ByteBuffer) {
        val remaining = inputBuffer.remaining()
        if (remaining == 0) return

        val out = if (outputBuffer.capacity() < remaining) {
            ByteBuffer.allocateDirect(remaining).order(ByteOrder.nativeOrder())
        } else {
            outputBuffer.clear()
            outputBuffer
        }

        if (inputFormat.encoding == C.ENCODING_PCM_FLOAT) {
            val count = remaining / 4
            val floats = FloatArray(count)
            inputBuffer.asFloatBuffer().get(floats)
            inputBuffer.position(inputBuffer.position() + remaining)
            bridge?.processInterleavedStereo(floats)
            updateMeter(floats)
            out.asFloatBuffer().put(floats)
            out.limit(remaining)
        } else {
            val count = remaining / 2
            val floats = FloatArray(count)
            val sb = inputBuffer.asShortBuffer()
            for (i in 0 until count) {
                floats[i] = sb.get(i) / 32768f
            }
            inputBuffer.position(inputBuffer.position() + remaining)
            bridge?.processInterleavedStereo(floats)
            updateMeter(floats)
            val outSb = out.asShortBuffer()
            for (i in 0 until count) {
                outSb.put(i, (floats[i].coerceIn(-1f, 1f) * 32767f).toInt().toShort())
            }
            out.limit(remaining)
        }
        outputBuffer = out
    }

    private fun updateMeter(samples: FloatArray) {
        if (samples.isEmpty()) return
        var peak = 0f
        val bins = FloatArray(24)
        val step = (samples.size / 24).coerceAtLeast(1)
        for (b in 0 until 24) {
            val start = b * step
            val end = (start + step).coerceAtMost(samples.size)
            var sum = 0f
            for (i in start until end) {
                val a = abs(samples[i])
                sum += a
                if (a > peak) peak = a
            }
            bins[b] = (sum / (end - start).coerceAtLeast(1) * 2.2f).coerceIn(0f, 1f)
        }
        _rmsLevel.value = peak.coerceIn(0f, 1f)
        _spectrumBands.value = bins
    }

    override fun queueEndOfStream() {
        inputEnded = true
    }

    override fun getOutput(): ByteBuffer {
        val out = outputBuffer
        outputBuffer = AudioProcessor.EMPTY_BUFFER
        return out
    }

    override fun isEnded(): Boolean = inputEnded && outputBuffer === AudioProcessor.EMPTY_BUFFER

    override fun flush() {
        outputBuffer = AudioProcessor.EMPTY_BUFFER
        inputEnded = false
    }

    override fun reset() {
        flush()
        bridge?.release()
        bridge = null
        inputFormat = AudioProcessor.AudioFormat.NOT_SET
        outputFormat = AudioProcessor.AudioFormat.NOT_SET
    }
}
