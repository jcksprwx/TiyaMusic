package com.tiya.music.ui.screens

import androidx.compose.foundation.Image
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Equalizer
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.tiya.music.BuildConfig
import com.tiya.music.R
import com.tiya.music.domain.ThemeMode
import com.tiya.music.domain.Track
import com.tiya.music.ui.TiyaViewModel
import com.tiya.music.ui.components.TiyaArtwork
import com.tiya.music.ui.components.TrackRow
import com.tiya.music.ui.theme.TiyaThemeCatalog

@Composable
fun HomeScreen(vm: TiyaViewModel, onOpenEqualizer: () -> Unit) {
    val recent by vm.recentlyPlayed.collectAsState()
    val added by vm.recentlyAdded.collectAsState()
    val favorites by vm.favorites.collectAsState()
    val playback by vm.playback.collectAsState()
    val analytics by vm.analytics.collectAsState()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item {
            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                Image(painter = painterResource(R.drawable.tiya_logo), contentDescription = null, modifier = Modifier.size(36.dp))
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text("TiyaMusic", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
                    Text(
                        "${analytics.onlineTotal} listening live · Android ${analytics.androidOnline}",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
                IconButton(onClick = onOpenEqualizer) {
                    Icon(Icons.Rounded.Equalizer, contentDescription = "Equalizer")
                }
            }
        }

        if (recent.isNotEmpty()) {
            item {
                Text("Recently Played", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
                Spacer(Modifier.height(8.dp))
                LazyRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    itemsIndexed(recent) { idx, track ->
                        Column(
                            modifier = Modifier
                                .width(132.dp)
                                .clickable { vm.player.playQueue(recent, idx) },
                        ) {
                            TiyaArtwork(artworkUri = track.artworkUri, size = 132.dp, cornerRadius = 16.dp)
                            Spacer(Modifier.height(6.dp))
                            Text(track.title, maxLines = 1, style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.Medium)
                            Text(track.artist, maxLines = 1, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }

        if (favorites.isNotEmpty()) {
            item { Text("Favorites (${favorites.size})", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold) }
            itemsIndexed(favorites.take(10)) { idx, t ->
                TrackRow(
                    track = t,
                    isPlaying = playback.currentTrack?.id == t.id,
                    onClick = { vm.player.playQueue(favorites, idx) },
                    onToggleFavorite = { vm.toggleFavorite(t) },
                )
            }
        }

        item {
            Text("Recently Added", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold)
        }
        if (added.isEmpty()) {
            item {
                Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                    Column(modifier = Modifier.padding(16.dp)) {
                        Text("No tracks scanned yet", fontWeight = FontWeight.SemiBold)
                        Spacer(Modifier.height(6.dp))
                        Text("Scan your device music or pick a folder from Library.", style = MaterialTheme.typography.bodySmall)
                        Spacer(Modifier.height(10.dp))
                        Button(onClick = { vm.refreshLocalLibrary() }) { Text("Scan Local Music") }
                    }
                }
            }
        } else {
            itemsIndexed(added) { idx, t ->
                TrackRow(
                    track = t,
                    isPlaying = playback.currentTrack?.id == t.id,
                    onClick = { vm.player.playQueue(added, idx) },
                    onToggleFavorite = { vm.toggleFavorite(t) },
                )
            }
        }
    }
}

@Composable
fun LibraryScreen(vm: TiyaViewModel, onPickSafFolder: () -> Unit) {
    val tracks by vm.allTracks.collectAsState()
    val playback by vm.playback.collectAsState()
    val scanCount by vm.scanCount.collectAsState()
    var filterTab by remember { mutableStateOf("Tracks") }

    Column(modifier = Modifier.fillMaxSize().padding(horizontal = 16.dp)) {
        Spacer(Modifier.height(12.dp))
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
            Text("Library (${tracks.size})", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, modifier = Modifier.weight(1f))
            IconButton(onClick = onPickSafFolder) { Icon(Icons.Rounded.FolderOpen, contentDescription = "Add folder") }
            IconButton(onClick = { vm.refreshLocalLibrary() }) { Icon(Icons.Rounded.Refresh, contentDescription = "Scan") }
        }
        if (scanCount != null) {
            Text("Scanned $scanCount tracks", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(vertical = 8.dp)) {
            listOf("Tracks", "Artists", "Albums").forEach { tab ->
                FilterChip(selected = filterTab == tab, onClick = { filterTab = tab }, label = { Text(tab) })
            }
        }

        when (filterTab) {
            "Tracks" -> LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                itemsIndexed(tracks) { idx, t ->
                    TrackRow(
                        track = t,
                        isPlaying = playback.currentTrack?.id == t.id,
                        onClick = { vm.player.playQueue(tracks, idx) },
                        onToggleFavorite = { vm.toggleFavorite(t) },
                        onMoreClick = { vm.enqueueDownload(t) },
                    )
                }
            }
            "Artists" -> {
                val grouped = tracks.groupBy { it.artist }.toList().sortedBy { it.first }
                LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(grouped) { (artist, list) ->
                        Card(
                            modifier = Modifier.fillMaxWidth().clickable { vm.player.playQueue(list, 0) },
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                        ) {
                            Column(modifier = Modifier.padding(14.dp)) {
                                Text(artist, fontWeight = FontWeight.SemiBold)
                                Text("${list.size} songs", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }
                }
            }
            else -> {
                val grouped = tracks.groupBy { it.album.ifBlank { "Singles" } }.toList().sortedBy { it.first }
                LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    items(grouped) { (album, list) ->
                        Card(
                            modifier = Modifier.fillMaxWidth().clickable { vm.player.playQueue(list, 0) },
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                        ) {
                            Row(modifier = Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
                                TiyaArtwork(artworkUri = list.firstOrNull()?.artworkUri, size = 48.dp)
                                Spacer(Modifier.width(12.dp))
                                Column {
                                    Text(album, fontWeight = FontWeight.SemiBold)
                                    Text("${list.size} songs", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun SearchScreen(vm: TiyaViewModel) {
    val query by vm.searchQuery.collectAsState()
    val local by vm.localSearchResults.collectAsState()
    val online by vm.onlineSearchResults.collectAsState()
    val searching by vm.isSearchingOnline.collectAsState()
    val playback by vm.playback.collectAsState()

    Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
        OutlinedTextField(
            value = query,
            onValueChange = vm::onSearchQueryChanged,
            modifier = Modifier.fillMaxWidth(),
            placeholder = { Text("Search local library or YouTube Music…") },
            singleLine = true,
            shape = RoundedCornerShape(16.dp),
            trailingIcon = {
                IconButton(onClick = { vm.searchOnline() }) {
                    Icon(Icons.Rounded.Search, contentDescription = "Search YouTube Music")
                }
            },
        )
        Spacer(Modifier.height(10.dp))
        Button(onClick = { vm.searchOnline() }, enabled = query.isNotBlank() && !searching, modifier = Modifier.fillMaxWidth()) {
            Text(if (searching) "Searching YouTube Music…" else "Search Online (YouTube Music)")
        }
        Spacer(Modifier.height(12.dp))
        LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            if (local.isNotEmpty()) {
                item { Text("Local Results", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.Bold) }
                itemsIndexed(local) { idx, t ->
                    TrackRow(
                        track = t,
                        isPlaying = playback.currentTrack?.id == t.id,
                        onClick = { vm.player.playQueue(local, idx) },
                        onToggleFavorite = { vm.toggleFavorite(t) },
                    )
                }
            }
            if (online.isNotEmpty()) {
                item { Text("YouTube Music", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.Bold) }
                itemsIndexed(online) { idx, t ->
                    TrackRow(
                        track = t,
                        isPlaying = playback.currentTrack?.id == t.id,
                        onClick = { vm.player.playQueue(online, idx) },
                        onToggleFavorite = { vm.toggleFavorite(t) },
                    )
                }
            }
        }
    }
}

@Composable
fun PlaylistsScreen(vm: TiyaViewModel) {
    val playlists by vm.playlists.collectAsState()
    val downloads by vm.downloads.collectAsState()
    var showCreate by remember { mutableStateOf(false) }
    var newName by remember { mutableStateOf("") }

    Scaffold(
        floatingActionButton = {
            FloatingActionButton(onClick = { showCreate = true }) {
                Icon(Icons.Rounded.Add, contentDescription = "New playlist")
            }
        },
    ) { padding ->
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(padding).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            item { Text("Playlists", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold) }
            items(playlists) { pl ->
                val plTracks by vm.observePlaylistTracks(pl.id).collectAsState(initial = emptyList())
                Card(
                    modifier = Modifier.fillMaxWidth().clickable {
                        if (plTracks.isNotEmpty()) vm.player.playQueue(plTracks, 0)
                    },
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                ) {
                    Row(modifier = Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                        TiyaArtwork(artworkUri = plTracks.firstOrNull()?.artworkUri, size = 48.dp)
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(pl.name, fontWeight = FontWeight.SemiBold)
                            Text("${plTracks.size} songs", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                        IconButton(onClick = { vm.deletePlaylist(pl.id) }) {
                            Icon(Icons.Rounded.Delete, contentDescription = "Delete")
                        }
                    }
                }
            }
            if (downloads.isNotEmpty()) {
                item {
                    Spacer(Modifier.height(8.dp))
                    Text("Downloads (${downloads.size})", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                }
                items(downloads) { dl ->
                    Row(modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.Download, contentDescription = null, modifier = Modifier.size(18.dp))
                        Spacer(Modifier.width(8.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(dl.title, maxLines = 1)
                            Text("${dl.format} · ${dl.status}", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
    }

    if (showCreate) {
        AlertDialog(
            onDismissRequest = { showCreate = false },
            title = { Text("New Playlist") },
            text = {
                OutlinedTextField(value = newName, onValueChange = { newName = it }, placeholder = { Text("Playlist name") }, singleLine = true)
            },
            confirmButton = {
                TextButton(onClick = {
                    vm.createPlaylist(newName)
                    newName = ""
                    showCreate = false
                }) { Text("Create") }
            },
            dismissButton = { TextButton(onClick = { showCreate = false }) { Text("Cancel") } },
        )
    }
}

@Composable
fun SettingsScreen(vm: TiyaViewModel, onOpenEqualizer: () -> Unit) {
    val settings by vm.settings.collectAsState()
    val analytics by vm.analytics.collectAsState()
    var cookieInput by remember { mutableStateOf("") }
    var signedIn by remember { mutableStateOf(vm.isYtmSignedIn()) }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item { Text("Settings", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold) }

        item {
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Appearance & Themes", fontWeight = FontWeight.SemiBold)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        ThemeMode.entries.forEach { mode ->
                            FilterChip(
                                selected = settings.themeMode == mode,
                                onClick = { vm.updateTheme(mode = mode) },
                                label = { Text(mode.name.lowercase().replaceFirstChar { it.uppercase() }) },
                            )
                        }
                    }
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(TiyaThemeCatalog.PRESETS) { preset ->
                            FilterChip(
                                selected = settings.themePresetId == preset.id,
                                onClick = { vm.updateTheme(presetId = preset.id) },
                                label = { Text(preset.name) },
                            )
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Dynamic album colors", modifier = Modifier.weight(1f))
                        Switch(checked = settings.dynamicArtworkColors, onCheckedChange = { vm.updateTheme(dynamicArt = it) })
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Spectrum visualizer", modifier = Modifier.weight(1f))
                        Switch(checked = settings.visualizerEnabled, onCheckedChange = { vm.updateVisuals(visualizer = it) })
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text("Vinyl disc skin", modifier = Modifier.weight(1f))
                        Switch(checked = settings.vinylSkinEnabled, onCheckedChange = { vm.updateVisuals(vinyl = it) })
                    }
                }
            }
        }

        item {
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("Audio, DSP & Downloads", fontWeight = FontWeight.SemiBold)
                    OutlinedButton(onClick = onOpenEqualizer, modifier = Modifier.fillMaxWidth()) {
                        Text("Open 10-Band Equalizer & DSP")
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf("M4A", "MP3", "OPUS", "FLAC", "WAV").forEach { fmt ->
                            FilterChip(
                                selected = settings.downloadFormat == fmt,
                                onClick = { vm.updateDownloadFormat(fmt) },
                                label = { Text(fmt) },
                            )
                        }
                    }
                    OutlinedButton(onClick = { vm.clearCache() }, modifier = Modifier.fillMaxWidth()) {
                        Text("Clear Audio Cache")
                    }
                }
            }
        }

        item {
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text("YouTube Music Account", fontWeight = FontWeight.SemiBold)
                    if (signedIn) {
                        Text("Signed in (stored in Android Keystore)", style = MaterialTheme.typography.bodySmall)
                        OutlinedButton(onClick = { vm.signOutYtm(); signedIn = false }) { Text("Sign out") }
                    } else {
                        OutlinedTextField(
                            value = cookieInput,
                            onValueChange = { cookieInput = it },
                            placeholder = { Text("Paste music.youtube.com Cookie header") },
                            modifier = Modifier.fillMaxWidth(),
                            singleLine = true,
                        )
                        Button(onClick = {
                            if (cookieInput.isNotBlank()) {
                                vm.saveYtmCookie(cookieInput)
                                cookieInput = ""
                                signedIn = true
                            }
                        }) { Text("Save Cookie Securely") }
                    }
                }
            }
        }

        item {
            Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant)) {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text("About TiyaMusic Android", fontWeight = FontWeight.SemiBold)
                    Text("Version ${BuildConfig.VERSION_NAME} · GPL-3.0-only", style = MaterialTheme.typography.bodySmall)
                    Text(
                        "Live listeners: ${analytics.onlineTotal} (Windows ${analytics.windowsOnline} · Android ${analytics.androidOnline} · Web ${analytics.webOnline}) · ${analytics.totalSessions} total sessions",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        }
    }
}
