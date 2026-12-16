package com.tiya.music.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.Speaker
import androidx.compose.material.icons.rounded.Timeline
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import coil.compose.AsyncImage
import com.tiya.music.R
import com.tiya.music.core.Formatters
import com.tiya.music.domain.AudioPipelineState
import com.tiya.music.domain.Track

@Composable
fun TiyaArtwork(
    artworkUri: String?,
    size: Dp,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = 12.dp,
) {
    Box(
        modifier = modifier
            .size(size)
            .clip(RoundedCornerShape(cornerRadius))
            .background(MaterialTheme.colorScheme.surfaceVariant),
        contentAlignment = Alignment.Center,
    ) {
        if (!artworkUri.isNullOrBlank()) {
            AsyncImage(
                model = artworkUri,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.matchParentSize(),
            )
        } else {
            Image(
                painter = painterResource(R.drawable.tiya_logo),
                contentDescription = null,
                modifier = Modifier.size(size * 0.65f),
            )
        }
    }
}

@Composable
fun VinylArtwork(
    artworkUri: String?,
    isPlaying: Boolean,
    size: Dp,
) {
    val infiniteTransition = rememberInfiniteTransition(label = "vinyl")
    val angle by infiniteTransition.animateFloat(
        initialValue = 0f,
        targetValue = 360f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 12000, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "vinyl_angle",
    )
    Box(
        modifier = Modifier
            .size(size)
            .rotate(if (isPlaying) angle else 0f)
            .clip(CircleShape)
            .background(Color(0xFF101012))
            .border(6.dp, Color(0xFF282428), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        TiyaArtwork(artworkUri = artworkUri, size = size * 0.68f, cornerRadius = size)
        Box(
            modifier = Modifier
                .size(18.dp)
                .clip(CircleShape)
                .background(MaterialTheme.colorScheme.background),
        )
    }
}

@Composable
fun TrackRow(
    track: Track,
    isPlaying: Boolean,
    onClick: () -> Unit,
    onToggleFavorite: () -> Unit,
    onMoreClick: (() -> Unit)? = null,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        TiyaArtwork(artworkUri = track.artworkUri, size = 50.dp, cornerRadius = 10.dp)
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = track.title,
                style = MaterialTheme.typography.titleSmall,
                fontWeight = if (isPlaying) FontWeight.Bold else FontWeight.Medium,
                color = if (isPlaying) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = listOfNotNull(
                    track.artist.takeIf { it.isNotBlank() },
                    Formatters.duration(track.durationMs).takeIf { track.durationMs > 0 },
                ).joinToString(" · "),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        IconButton(onClick = onToggleFavorite) {
            Icon(
                imageVector = if (track.isFavorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                contentDescription = "Favorite",
                tint = if (track.isFavorite) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        if (onMoreClick != null) {
            IconButton(onClick = onMoreClick) {
                Icon(Icons.Rounded.MoreVert, contentDescription = "More")
            }
        }
    }
}

@Composable
fun MiniPlayer(
    track: Track,
    isPlaying: Boolean,
    progress: Float,
    onOpenNowPlaying: () -> Unit,
    onTogglePlayPause: () -> Unit,
    onNext: () -> Unit,
) {
    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 10.dp, vertical = 6.dp)
            .clip(RoundedCornerShape(18.dp))
            .clickable(onClick = onOpenNowPlaying),
        color = MaterialTheme.colorScheme.surfaceVariant,
        tonalElevation = 4.dp,
    ) {
        Column {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 10.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TiyaArtwork(artworkUri = track.artworkUri, size = 44.dp, cornerRadius = 10.dp)
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = track.title,
                        style = MaterialTheme.typography.titleSmall,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = track.artist,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = onTogglePlayPause) {
                    Icon(
                        imageVector = if (isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = "Play/Pause",
                    )
                }
                IconButton(onClick = onNext) {
                    Icon(Icons.Rounded.SkipNext, contentDescription = "Next")
                }
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(2.5.dp)
                    .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.1f)),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth(progress.coerceIn(0f, 1f))
                        .height(2.5.dp)
                        .background(MaterialTheme.colorScheme.primary),
                )
            }
        }
    }
}

@Composable
fun SpectrumVisualizer(
    bands: FloatArray,
    isPlaying: Boolean,
    accent: Color,
    modifier: Modifier = Modifier,
) {
    Canvas(modifier = modifier.fillMaxWidth().height(42.dp)) {
        val count = bands.size.coerceAtLeast(1)
        val barWidth = size.width / (count * 1.6f)
        val gap = (size.width - count * barWidth) / (count - 1).coerceAtLeast(1)
        for (i in 0 until count) {
            val level = if (isPlaying) bands[i].coerceIn(0.08f, 1f) else 0.08f
            val h = size.height * level
            val x = i * (barWidth + gap) + barWidth / 2f
            drawLine(
                color = accent.copy(alpha = 0.35f + 0.65f * level),
                start = Offset(x, size.height),
                end = Offset(x, size.height - h),
                strokeWidth = barWidth,
                cap = StrokeCap.Round,
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AudioFormatDetailsSheet(
    track: Track,
    pipeline: AudioPipelineState,
    isPlaying: Boolean,
    onDismiss: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var showPipeline by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color(0xFF211A1B),
        contentColor = Color.White,
        shape = RoundedCornerShape(topStart = 28.dp, topEnd = 28.dp),
    ) {
        AnimatedContent(
            targetState = showPipeline,
            transitionSpec = {
                if (targetState) {
                    (slideInHorizontally { it / 3 } + fadeIn()) togetherWith
                        (slideOutHorizontally { -it / 3 } + fadeOut())
                } else {
                    (slideInHorizontally { -it / 3 } + fadeIn()) togetherWith
                        (slideOutHorizontally { it / 3 } + fadeOut())
                }
            },
            label = "audio_sheet_transition",
        ) { inPipeline ->
            if (!inPipeline) {
                FormatDetailsContent(
                    track = track,
                    pipeline = pipeline,
                    onPipelineClick = { showPipeline = true },
                    onClose = onDismiss,
                )
            } else {
                AudioPipelineContent(
                    pipeline = pipeline,
                    isPlaying = isPlaying,
                    onBack = { showPipeline = false },
                    onDone = onDismiss,
                )
            }
        }
    }
}

@Composable
private fun FormatDetailsContent(
    track: Track,
    pipeline: AudioPipelineState,
    onPipelineClick: () -> Unit,
    onClose: () -> Unit,
) {
    val accent = MaterialTheme.colorScheme.primary
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 8.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(46.dp)
                    .clip(CircleShape)
                    .background(accent.copy(alpha = 0.2f)),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Rounded.GraphicEq, contentDescription = null, tint = accent)
            }
            Spacer(Modifier.width(12.dp))
            Column {
                Text("Audio Format Details", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                Text(pipeline.qualityTier, style = MaterialTheme.typography.labelMedium, color = accent)
            }
        }
        Spacer(Modifier.height(14.dp))

        DetailCard {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(Icons.Rounded.MusicNote, contentDescription = null, tint = accent)
                Spacer(Modifier.width(12.dp))
                Column {
                    Text(track.title, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(track.artist, style = MaterialTheme.typography.bodySmall, color = Color.White.copy(alpha = 0.65f))
                }
            }
        }
        Spacer(Modifier.height(10.dp))

        DetailCard {
            Text("AUDIO SPECIFICATIONS", style = MaterialTheme.typography.labelSmall, color = Color.White.copy(alpha = 0.55f))
            Spacer(Modifier.height(8.dp))
            SpecLine("Codec / Format", pipeline.codec, accent)
            SpecLine("Resolution", "${Formatters.sampleRateKhz(pipeline.sourceSampleRateHz)} · ${pipeline.sourceBitDepth}-bit", accent)
            SpecLine("Bitrate", if (pipeline.bitrateKbps > 0) "${pipeline.bitrateKbps} kbps" else "Variable", accent)
            SpecLine("Channels", if (pipeline.channels == 1) "Mono (1 Channel)" else "Stereo (${pipeline.channels} Channels)", accent)
        }
        Spacer(Modifier.height(10.dp))

        DetailCard {
            Text("OUTPUT & ROUTING", style = MaterialTheme.typography.labelSmall, color = Color.White.copy(alpha = 0.55f))
            Spacer(Modifier.height(8.dp))
            SpecLine("Active Device", pipeline.outputDeviceName, accent)
            SpecLine(
                "Signal Path",
                if (pipeline.resampled) {
                    "Resampled (${Formatters.sampleRateKhz(pipeline.sourceSampleRateHz)} → ${Formatters.sampleRateKhz(pipeline.outputSampleRateHz)})"
                } else {
                    "Native rate (${Formatters.sampleRateKhz(pipeline.outputSampleRateHz)})"
                },
                accent,
            )
            SpecLine("Output Format", pipeline.outputFormatLabel, accent)
            SpecLine("Direct Output", if (pipeline.directOutputAvailable) "USB DAC Active" else "Android Mixer", accent)
        }
        Spacer(Modifier.height(10.dp))

        DetailCard {
            Text("SOURCE & STORAGE", style = MaterialTheme.typography.labelSmall, color = Color.White.copy(alpha = 0.55f))
            Spacer(Modifier.height(8.dp))
            SpecLine("Provider", pipeline.provider, accent)
        }
        Spacer(Modifier.height(16.dp))

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            FilledTonalButton(
                onClick = onPipelineClick,
                modifier = Modifier.weight(1f).height(46.dp),
                shape = RoundedCornerShape(24.dp),
            ) {
                Icon(Icons.Rounded.Timeline, contentDescription = null, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text("Pipeline view")
            }
            Button(
                onClick = onClose,
                modifier = Modifier.weight(1f).height(46.dp),
                shape = RoundedCornerShape(24.dp),
                colors = ButtonDefaults.buttonColors(containerColor = accent, contentColor = Color(0xFF1A0F10)),
            ) {
                Text("Close", fontWeight = FontWeight.SemiBold)
            }
        }
        Spacer(Modifier.height(16.dp))
    }
}

@Composable
private fun AudioPipelineContent(
    pipeline: AudioPipelineState,
    isPlaying: Boolean,
    onBack: () -> Unit,
    onDone: () -> Unit,
) {
    val accent = MaterialTheme.colorScheme.primary
    val pulseAnim = rememberInfiniteTransition(label = "pipeline_pulse")
    val pulse by pulseAnim.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1800, easing = LinearEasing)),
        label = "pulse_t",
    )

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 8.dp),
    ) {
        Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Column(modifier = Modifier.weight(1f)) {
                Text("Audio Pipeline", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                Text("Live signal path, decoder to output", style = MaterialTheme.typography.bodySmall, color = Color.White.copy(alpha = 0.65f))
            }
            IconButton(onClick = onDone) {
                Icon(Icons.Rounded.Close, contentDescription = "Close")
            }
        }
        HorizontalDivider(modifier = Modifier.padding(vertical = 10.dp), color = Color.White.copy(alpha = 0.1f))

        Box(modifier = Modifier.fillMaxWidth()) {
            // Animated vertical signal line
            Canvas(modifier = Modifier.matchParentSize()) {
                val x = 18.dp.toPx()
                val topY = 20.dp.toPx()
                val botY = size.height - 24.dp.toPx()
                if (botY > topY) {
                    drawLine(Color.White.copy(alpha = 0.16f), Offset(x, topY), Offset(x, botY), strokeWidth = 2.dp.toPx())
                    if (isPlaying) {
                        val py = topY + (botY - topY) * pulse
                        drawCircle(accent.copy(alpha = 0.3f), radius = 7.dp.toPx(), center = Offset(x, py))
                        drawCircle(accent, radius = 3.5.dp.toPx(), center = Offset(x, py))
                    }
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(18.dp)) {
                PipelineNode(Icons.Rounded.MusicNote, "TRACK INFO", accent) {
                    Text(pipeline.provider, fontWeight = FontWeight.Bold)
                    Spacer(Modifier.height(6.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(
                            pipeline.codec,
                            Formatters.sampleRateKhz(pipeline.sourceSampleRateHz),
                            "${pipeline.bitrateKbps} kbps",
                            if (pipeline.channels == 1) "Mono" else "Stereo",
                        ).forEach { badge ->
                            Box(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(8.dp))
                                    .background(Color.White.copy(alpha = 0.12f))
                                    .padding(horizontal = 8.dp, vertical = 3.dp),
                            ) {
                                Text(badge, style = MaterialTheme.typography.labelSmall)
                            }
                        }
                    }
                }
                PipelineNode(Icons.Rounded.Tune, "DECODER", accent) {
                    Text("Decoder Name: ${pipeline.decoderName}", style = MaterialTheme.typography.bodySmall)
                }
                PipelineNode(Icons.Rounded.Timeline, "RESAMPLER", accent) {
                    Text("I/O Rate: ${Formatters.sampleRateKhz(pipeline.sourceSampleRateHz)} → ${Formatters.sampleRateKhz(pipeline.outputSampleRateHz)}", style = MaterialTheme.typography.bodySmall)
                    Text("Type: ${pipeline.resamplerType}", style = MaterialTheme.typography.bodySmall)
                    Text("Quality: ${if (pipeline.resampled) "Resampled" else "Passthrough"}", style = MaterialTheme.typography.bodySmall)
                }
                PipelineNode(Icons.Rounded.GraphicEq, "DSP", accent) {
                    Text("PCM Format: ${pipeline.outputFormatLabel}", style = MaterialTheme.typography.bodySmall)
                    Text("Effects: ${pipeline.dspEffectsSummary}", style = MaterialTheme.typography.bodySmall)
                    Text("Tempo: ${String.format("%.2fx", pipeline.tempo)}", style = MaterialTheme.typography.bodySmall)
                    Text("Buffer: ${pipeline.bufferMs} ms", style = MaterialTheme.typography.bodySmall)
                }
                PipelineNode(Icons.Rounded.Speaker, "OUTPUT", accent) {
                    Text("Device: ${pipeline.outputDeviceName} (${pipeline.outputDeviceType})", style = MaterialTheme.typography.bodySmall)
                    Text("AudioTrack: ${pipeline.outputFormatLabel} / ${Formatters.sampleRateKhz(pipeline.outputSampleRateHz)}", style = MaterialTheme.typography.bodySmall)
                    Text("Volume: ${pipeline.volumePercent}%", style = MaterialTheme.typography.bodySmall)
                }
            }
        }
        Spacer(Modifier.height(18.dp))
        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            FilledTonalButton(
                onClick = onBack,
                modifier = Modifier.weight(1f).height(46.dp),
                shape = RoundedCornerShape(24.dp),
            ) {
                Text("Details")
            }
            Button(
                onClick = onDone,
                modifier = Modifier.weight(1f).height(46.dp),
                shape = RoundedCornerShape(24.dp),
                colors = ButtonDefaults.buttonColors(containerColor = accent, contentColor = Color(0xFF1A0F10)),
            ) {
                Text("Done", fontWeight = FontWeight.SemiBold)
            }
        }
        Spacer(Modifier.height(16.dp))
    }
}

@Composable
private fun DetailCard(content: @Composable () -> Unit) {
    Surface(
        modifier = Modifier.fillMaxWidth(),
        color = Color.White.copy(alpha = 0.06f),
        shape = RoundedCornerShape(16.dp),
    ) {
        Column(modifier = Modifier.padding(14.dp)) {
            content()
        }
    }
}

@Composable
private fun SpecLine(label: String, value: String, accent: Color) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(accent),
        )
        Spacer(Modifier.width(10.dp))
        Text(label, modifier = Modifier.weight(1f), style = MaterialTheme.typography.bodySmall, color = Color.White.copy(alpha = 0.72f))
        Text(value, style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.SemiBold, color = Color.White)
    }
}

@Composable
private fun PipelineNode(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    title: String,
    accent: Color,
    content: @Composable () -> Unit,
) {
    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
        Box(
            modifier = Modifier
                .size(36.dp)
                .clip(CircleShape)
                .background(Color(0xFF2B2324))
                .border(1.dp, accent.copy(alpha = 0.55f), CircleShape),
            contentAlignment = Alignment.Center,
        ) {
            Icon(icon, contentDescription = null, modifier = Modifier.size(18.dp), tint = Color.White)
        }
        Spacer(Modifier.width(14.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.labelSmall, color = Color.White.copy(alpha = 0.55f))
            Spacer(Modifier.height(4.dp))
            content()
        }
    }
}
