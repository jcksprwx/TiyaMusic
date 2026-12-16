package com.tiya.music

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistPlay
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.windowsizeclass.ExperimentalMaterial3WindowSizeClassApi
import androidx.compose.material3.windowsizeclass.WindowWidthSizeClass
import androidx.compose.material3.windowsizeclass.calculateWindowSizeClass
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.core.content.ContextCompat
import androidx.hilt.navigation.compose.hiltViewModel
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import com.tiya.music.core.Formatters
import com.tiya.music.ui.TiyaViewModel
import com.tiya.music.ui.components.MiniPlayer
import com.tiya.music.ui.screens.EqualizerScreen
import com.tiya.music.ui.screens.HomeScreen
import com.tiya.music.ui.screens.LibraryScreen
import com.tiya.music.ui.screens.LyricsScreen
import com.tiya.music.ui.screens.NowPlayingScreen
import com.tiya.music.ui.screens.PlaylistsScreen
import com.tiya.music.ui.screens.SearchScreen
import com.tiya.music.ui.screens.SettingsScreen
import com.tiya.music.ui.theme.TiyaMusicTheme
import dagger.hilt.android.AndroidEntryPoint

private data class NavTab(val route: String, val label: String, val icon: ImageVector)

@AndroidEntryPoint
class MainActivity : ComponentActivity() {
    @OptIn(ExperimentalMaterial3WindowSizeClassApi::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val vm: TiyaViewModel = hiltViewModel()
            val settings by vm.settings.collectAsState()
            val playback by vm.playback.collectAsState()
            val widthClass = calculateWindowSizeClass(this).widthSizeClass
            val useRail = widthClass != WindowWidthSizeClass.Compact

            val permLauncher = rememberLauncherForActivityResult(
                ActivityResultContracts.RequestMultiplePermissions(),
            ) { granted ->
                if (granted.values.any { it }) vm.refreshLocalLibrary()
            }

            val safLauncher = rememberLauncherForActivityResult(
                ActivityResultContracts.OpenDocumentTree(),
            ) { uri ->
                if (uri != null) {
                    runCatching {
                        contentResolver.takePersistableUriPermission(
                            uri,
                            Intent.FLAG_GRANT_READ_URI_PERMISSION,
                        )
                    }
                    vm.addSafFolder(uri)
                }
            }

            LaunchedEffect(Unit) {
                val needed = buildList {
                    if (Build.VERSION.SDK_INT >= 33) {
                        add(Manifest.permission.READ_MEDIA_AUDIO)
                        add(Manifest.permission.POST_NOTIFICATIONS)
                    } else {
                        add(Manifest.permission.READ_EXTERNAL_STORAGE)
                    }
                }.filter {
                    ContextCompat.checkSelfPermission(this@MainActivity, it) != PackageManager.PERMISSION_GRANTED
                }
                if (needed.isNotEmpty()) {
                    permLauncher.launch(needed.toTypedArray())
                } else {
                    vm.refreshLocalLibrary()
                }
            }

            TiyaMusicTheme(
                themeMode = settings.themeMode,
                presetId = settings.themePresetId,
                dynamicArtworkColors = settings.dynamicArtworkColors,
                artworkAccent = null,
                customAccentHex = settings.customAccentHex,
            ) {
                val navController = rememberNavController()
                val backStack by navController.currentBackStackEntryAsState()
                val currentRoute = backStack?.destination?.route
                val tabs = listOf(
                    NavTab("home", "Home", Icons.Rounded.Home),
                    NavTab("library", "Library", Icons.Rounded.LibraryMusic),
                    NavTab("search", "Search", Icons.Rounded.Search),
                    NavTab("playlists", "Playlists", Icons.AutoMirrored.Rounded.PlaylistPlay),
                    NavTab("settings", "Settings", Icons.Rounded.Settings),
                )
                val showChrome = currentRoute in tabs.map { it.route }

                Scaffold(
                    bottomBar = {
                        if (showChrome) {
                            Column {
                                playback.currentTrack?.let { track ->
                                    val prog = if (playback.durationMs > 0) {
                                        playback.positionMs.toFloat() / playback.durationMs.toFloat()
                                    } else {
                                        0f
                                    }
                                    MiniPlayer(
                                        track = track,
                                        isPlaying = playback.isPlaying,
                                        progress = prog,
                                        onOpenNowPlaying = { navController.navigate("now_playing") },
                                        onTogglePlayPause = { vm.player.togglePlayPause() },
                                        onNext = { vm.player.next() },
                                    )
                                }
                                if (!useRail) {
                                    NavigationBar {
                                        tabs.forEach { tab ->
                                            NavigationBarItem(
                                                selected = currentRoute == tab.route,
                                                onClick = {
                                                    navController.navigate(tab.route) {
                                                        popUpTo("home") { saveState = true }
                                                        launchSingleTop = true
                                                        restoreState = true
                                                    }
                                                },
                                                icon = { Icon(tab.icon, contentDescription = tab.label) },
                                                label = { Text(tab.label) },
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    },
                ) { padding ->
                    Row(modifier = Modifier.fillMaxSize().padding(padding)) {
                        if (showChrome && useRail) {
                            NavigationRail {
                                tabs.forEach { tab ->
                                    NavigationRailItem(
                                        selected = currentRoute == tab.route,
                                        onClick = {
                                            navController.navigate(tab.route) {
                                                popUpTo("home") { saveState = true }
                                                launchSingleTop = true
                                                restoreState = true
                                            }
                                        },
                                        icon = { Icon(tab.icon, contentDescription = tab.label) },
                                        label = { Text(tab.label) },
                                    )
                                }
                            }
                        }
                        Box(modifier = Modifier.weight(1f).fillMaxSize()) {
                            NavHost(navController = navController, startDestination = "home") {
                                composable("home") {
                                    HomeScreen(vm = vm, onOpenEqualizer = { navController.navigate("equalizer") })
                                }
                                composable("library") {
                                    LibraryScreen(vm = vm, onPickSafFolder = { safLauncher.launch(null) })
                                }
                                composable("search") { SearchScreen(vm = vm) }
                                composable("playlists") { PlaylistsScreen(vm = vm) }
                                composable("settings") {
                                    SettingsScreen(vm = vm, onOpenEqualizer = { navController.navigate("equalizer") })
                                }
                                composable("now_playing") {
                                    NowPlayingScreen(
                                        vm = vm,
                                        onBack = { navController.popBackStack() },
                                        onOpenLyrics = { navController.navigate("lyrics") },
                                        onOpenEqualizer = { navController.navigate("equalizer") },
                                    )
                                }
                                composable("lyrics") {
                                    LyricsScreen(vm = vm, onBack = { navController.popBackStack() })
                                }
                                composable("equalizer") {
                                    EqualizerScreen(vm = vm, onBack = { navController.popBackStack() })
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
