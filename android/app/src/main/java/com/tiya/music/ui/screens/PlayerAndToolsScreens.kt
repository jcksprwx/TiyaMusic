package com.tiya.music.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.Forward5
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Replay5
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.tiya.music.core.Formatters
import com.tiya.music.domain.EqState
import com.tiya.music.domain.RepeatMode
import com.tiya.music.lyrics.LyricsParser
import com.tiya.music.ui.TiyaViewModel
import com.tiya.music.ui.components.AudioFormatDetailsSheet
import com.tiya.music.ui.components.SpectrumVisualizer
import com.tiya.music.ui.components.TiyaArtwork
import com.tiya.music.ui.components.TrackRow
import com.tiya.music.ui.components.VinylArtwork

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun NowPlayingScreen(
    vm: TiyaViewModel,
    onBack: () -> Unit,
    onOpenLyrics: () -> Unit,
    onOpenEqualizer: () -> Unit,
) {
    val pb by vm.playback.collectAsState()
    val settings by vm.settings.collectAsState()
    val spectrum by vm.spectrum.collectAsState()
    val track = pb.currentTrack ?: return
    var showAudioSheet by remember { mutableStateOf(false) }
    var showQueueSheet by remember { mutableStateOf(false) }

    val accent = MaterialTheme.colorScheme.primary
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(
                Brush.verticalGradient(
                    listOf(accent.copy(alpha = 0.25f), MaterialTheme.colorScheme.background),
                ),
            ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 20.dp, vertical = 14.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                IconButton(onClick = onBack) {
                    Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Back")
                }
                Spacer(Modifier.weight(1f))
                Surface(
                    modifier = Modifier
                        .clip(RoundedCornerShape(20.dp))
                        .clickable { showAudioSheet = true },
                    color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.75f),
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Rounded.GraphicEq, contentDescription = null, modifier = Modifier.size(16.dp), tint = accent)
                        Spacer(Modifier.width(6.dp))
                        Text(
                            "${pb.pipeline.codec} · ${Formatters.sampleRateKhz(pb.pipeline.sourceSampleRateHz)}",
                            style = MaterialTheme.typography.labelMedium,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }
                Spacer(Modifier.width(6.dp))
                IconButton(onClick = onOpenEqualizer) {
                    Icon(Icons.Rounded.Equalizer, contentDescription = "EQ")
                }
            }

            Spacer(Modifier.weight(1f))
            if (settings.vinylSkinEnabled) {
                VinylArtwork(track.artworkUri, pb.isPlaying, 270.dp)
            } else {
                TiyaArtwork(track.artworkUri, size = 280.dp, cornerRadius = 24.dp)
            }
            Spacer(Modifier.height(20.dp))

            if (settings.visualizerEnabled) {
                SpectrumVisualizer(bands = spectrum, isPlaying = pb.isPlaying, accent = accent)
                Spacer(Modifier.height(12.dp))
            }

            Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(track.title, style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(track.artist, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1)
                    if (track.album.isNotBlank()) {
                        Text(track.album, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.75f), maxLines = 1)
                    }
                }
                IconButton(onClick = { vm.toggleFavorite(track) }) {
                    Icon(
                        if (track.isFavorite) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                        contentDescription = "Favorite",
                        tint = if (track.isFavorite) accent else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }

            Spacer(Modifier.height(10.dp))
            val dur = pb.durationMs.coerceAtLeast(1L)
            Slider(
                value = (pb.positionMs.toFloat() / dur.toFloat()).coerceIn(0f, 1f),
                onValueChange = { frac -> vm.player.seekTo((frac * dur).toLong()) },
            )
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(Formatters.duration(pb.positionMs), style = MaterialTheme.typography.labelSmall)
                Text(Formatters.duration(pb.durationMs), style = MaterialTheme.typography.labelSmall)
            }

            Spacer(Modifier.height(8.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconButton(onClick = { vm.player.toggleShuffle() }) {
                    Icon(
                        Icons.Rounded.Shuffle,
                        contentDescription = "Shuffle",
                        tint = if (pb.shuffleEnabled) accent else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                IconButton(onClick = { vm.player.skipBy(-5000L) }) {
                    Icon(Icons.Rounded.Replay5, contentDescription = "-5s")
                }
                IconButton(onClick = { vm.player.previous() }) {
                    Icon(Icons.Rounded.SkipPrevious, contentDescription = "Previous", modifier = Modifier.size(34.dp))
                }
                Box(
                    modifier = Modifier
                        .size(66.dp)
                        .clip(CircleShape)
                        .background(accent)
                        .clickable { vm.player.togglePlayPause() },
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        contentDescription = "Play/Pause",
                        tint = Color(0xFF140D0E),
                        modifier = Modifier.size(36.dp),
                    )
                }
                IconButton(onClick = { vm.player.next() }) {
                    Icon(Icons.Rounded.SkipNext, contentDescription = "Next", modifier = Modifier.size(34.dp))
                }
                IconButton(onClick = { vm.player.skipBy(5000L) }) {
                    Icon(Icons.Rounded.Forward5, contentDescription = "+5s")
                }
                IconButton(onClick = { vm.player.cycleRepeat() }) {
                    Icon(
                        if (pb.repeatMode == RepeatMode.ONE) Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                        contentDescription = "Repeat",
                        tint = if (pb.repeatMode != RepeatMode.OFF) accent else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }

            Spacer(Modifier.height(10.dp))
            Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                IconButton(onClick = onOpenLyrics) { Icon(Icons.Rounded.Lyrics, contentDescription = "Lyrics") }
                IconButton(onClick = {
                    val nextMins = if (pb.sleepTimerRemainingSec > 0) 0 else 15
                    vm.player.setSleepTimerMinutes(nextMins)
                }) {
                    Icon(
                        Icons.Rounded.Bedtime,
                        contentDescription = "Sleep Timer",
                        tint = if (pb.sleepTimerRemainingSec > 0) accent else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                IconButton(onClick = { showQueueSheet = true }) {
                    Icon(Icons.AutoMirrored.Rounded.QueueMusic, contentDescription = "Queue")
                }
            }
        }
    }

    if (showAudioSheet) {
        AudioFormatDetailsSheet(
            track = track,
            pipeline = pb.pipeline,
            isPlaying = pb.isPlaying,
            onDismiss = { showAudioSheet = false },
        )
    }

    if (showQueueSheet) {
        ModalBottomSheet(onDismissRequest = { showQueueSheet = false }) {
            Column(modifier = Modifier.padding(16.dp)) {
                Text("Up Next (${pb.queue.size})", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                Spacer(Modifier.height(8.dp))
                LazyColumn {
                    itemsIndexed(pb.queue) { idx, item ->
                        TrackRow(
                            track = item,
                            isPlaying = idx == pb.currentIndex,
                            onClick = { vm.player.playQueue(pb.queue, idx) },
                            onToggleFavorite = { vm.toggleFavorite(item) },
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun LyricsScreen(vm: TiyaViewModel, onBack: () -> Unit) {
    val pb by vm.playback.collectAsState()
    val doc by vm.lyrics.collectAsState()
    val listState = rememberLazyListState()
    val activeIdx = doc?.let { LyricsParser.activeLineIndex(it, pb.positionMs) } ?: -1

    LaunchedEffect(activeIdx) {
        if (activeIdx >= 0) {
            listState.animateScrollToItem(activeIdx.coerceAtLeast(0))
        }
    }

    Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onBack) { Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Back") }
            Column(modifier = Modifier.weight(1f)) {
                Text(pb.currentTrack?.title ?: "Lyrics", fontWeight = FontWeight.Bold, maxLines = 1)
                Text(doc?.provider ?: "No lyrics found", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            FilterChip(selected = false, onClick = { vm.adjustLyricsOffset(-250L) }, label = { Text("-0.25s") })
            Spacer(Modifier.width(4.dp))
            FilterChip(selected = false, onClick = { vm.adjustLyricsOffset(250L) }, label = { Text("+0.25s") })
        }
        Spacer(Modifier.height(12.dp))
        val lines = doc?.lines.orEmpty()
        if (lines.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text("No lyrics available for this track.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        } else {
            LazyColumn(
                state = listState,
                verticalArrangement = Arrangement.spacedBy(14.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                itemsIndexed(lines) { idx, line ->
                    val active = idx == activeIdx
                    Text(
                        text = line.text,
                        style = if (active) MaterialTheme.typography.headlineSmall else MaterialTheme.typography.titleMedium,
                        fontWeight = if (active) FontWeight.Bold else FontWeight.Normal,
                        color = if (active) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.55f),
                        textAlign = TextAlign.Center,
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable {
                                if (line.startMs > 0) vm.player.seekTo(line.startMs)
                            }
                            .padding(vertical = 4.dp),
                    )
                }
            }
        }
    }
}

@Composable
fun EqualizerScreen(vm: TiyaViewModel, onBack: () -> Unit) {
    val settings by vm.settings.collectAsState()
    val eq = settings.eqState

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onBack) { Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Back") }
            Text("10-Band Equalizer & DSP", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
            Switch(checked = eq.enabled, onCheckedChange = { vm.updateEq(eq.copy(enabled = it)) })
        }
        Spacer(Modifier.height(10.dp))

        LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            items(EqState.BUILTIN_PRESETS) { preset ->
                FilterChip(
                    selected = eq.activePreset == preset.name,
                    onClick = { vm.applyEqPreset(preset) },
                    label = { Text(preset.name) },
                )
            }
        }
        Spacer(Modifier.height(14.dp))

        EqState.BAND_LABELS.forEachIndexed { idx, label ->
            val db = eq.bandsDb.getOrElse(idx) { 0f }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("${label}Hz", modifier = Modifier.width(56.dp), style = MaterialTheme.typography.labelMedium)
                Slider(
                    value = db,
                    onValueChange = { v ->
                        val next = eq.bandsDb.toMutableList()
                        next[idx] = v
                        vm.updateEq(eq.copy(enabled = true, bandsDb = next, activePreset = "Custom"))
                    },
                    valueRange = -12f..12f,
                    modifier = Modifier.weight(1f),
                )
                Text(String.format("%+.1f dB", db), modifier = Modifier.width(62.dp), style = MaterialTheme.typography.labelSmall)
            }
        }

        Spacer(Modifier.height(12.dp))
        Text("Preamp: ${String.format("%+.1f dB", eq.preampDb)}", style = MaterialTheme.typography.labelMedium)
        Slider(
            value = eq.preampDb,
            onValueChange = { vm.updateEq(eq.copy(preampDb = it)) },
            valueRange = -12f..12f,
        )
        Text("Stereo Balance: ${String.format("%+.2f", eq.balance)}", style = MaterialTheme.typography.labelMedium)
        Slider(
            value = eq.balance,
            onValueChange = { vm.updateEq(eq.copy(balance = it)) },
            valueRange = -1f..1f,
        )
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Soft-knee Limiter", modifier = Modifier.weight(1f))
            Switch(checked = eq.limiterEnabled, onCheckedChange = { vm.updateEq(eq.copy(limiterEnabled = it)) })
        }
    }
}
