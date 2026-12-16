package com.tiya.music.audio

import android.content.Context
import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioFormat
import android.media.AudioManager
import android.os.Build
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import javax.inject.Inject
import javax.inject.Singleton

data class OutputRouteInfo(
    val deviceName: String = "Phone Speaker",
    val deviceTypeLabel: String = "Built-in",
    val maxSampleRateHz: Int = 48000,
    val supportsFloat: Boolean = true,
    val isUsbDac: Boolean = false,
)

@Singleton
class AudioDiagnosticsMonitor @Inject constructor(
    @ApplicationContext private val context: Context,
) {
    private val audioManager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private val _route = MutableStateFlow(readCurrentRoute())
    val route: StateFlow<OutputRouteInfo> = _route.asStateFlow()

    private val callback = object : AudioDeviceCallback() {
        override fun onAudioDevicesAdded(addedDevices: Array<out AudioDeviceInfo>?) {
            _route.value = readCurrentRoute()
        }

        override fun onAudioDevicesRemoved(removedDevices: Array<out AudioDeviceInfo>?) {
            _route.value = readCurrentRoute()
        }
    }

    init {
        audioManager.registerAudioDeviceCallback(callback, null)
    }

    fun refresh() {
        _route.value = readCurrentRoute()
    }

    private fun readCurrentRoute(): OutputRouteInfo {
        val outputs = audioManager.getDevices(AudioManager.GET_DEVICES_OUTPUTS)
        val priority = listOf(
            AudioDeviceInfo.TYPE_USB_DEVICE,
            AudioDeviceInfo.TYPE_USB_HEADSET,
            AudioDeviceInfo.TYPE_WIRED_HEADPHONES,
            AudioDeviceInfo.TYPE_WIRED_HEADSET,
            AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
            AudioDeviceInfo.TYPE_BLE_HEADSET,
            AudioDeviceInfo.TYPE_BUILTIN_SPEAKER,
        )
        val picked = priority.firstNotNullOfOrNull { type -> outputs.firstOrNull { it.type == type } }
            ?: outputs.firstOrNull()
            ?: return OutputRouteInfo()

        val name = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            picked.productName?.toString()?.takeIf { it.isNotBlank() } ?: typeName(picked.type)
        } else {
            typeName(picked.type)
        }
        val maxRate = picked.sampleRates.maxOrNull() ?: 48000
        val supportsFloat = picked.encodings.contains(AudioFormat.ENCODING_PCM_FLOAT)
        val usb = picked.type == AudioDeviceInfo.TYPE_USB_DEVICE ||
            picked.type == AudioDeviceInfo.TYPE_USB_HEADSET

        return OutputRouteInfo(
            deviceName = name,
            deviceTypeLabel = typeName(picked.type),
            maxSampleRateHz = maxRate,
            supportsFloat = supportsFloat,
            isUsbDac = usb,
        )
    }

    private fun typeName(type: Int): String = when (type) {
        AudioDeviceInfo.TYPE_USB_DEVICE, AudioDeviceInfo.TYPE_USB_HEADSET -> "USB DAC"
        AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, AudioDeviceInfo.TYPE_BLE_HEADSET -> "Bluetooth Audio"
        AudioDeviceInfo.TYPE_WIRED_HEADPHONES, AudioDeviceInfo.TYPE_WIRED_HEADSET -> "Wired Headphones"
        AudioDeviceInfo.TYPE_HDMI -> "HDMI"
        else -> "Built-in Speaker"
    }
}
