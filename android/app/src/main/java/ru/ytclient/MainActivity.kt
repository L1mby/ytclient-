package ru.ytclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.MergingMediaSource
import androidx.media3.exoplayer.source.ProgressiveMediaSource
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.okhttp.OkHttpDataSource
import androidx.media3.ui.PlayerView
import androidx.compose.ui.viewinterop.AndroidView
import androidx.compose.ui.platform.LocalContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import org.json.JSONObject
import uniffi.ytcore.*

data class VideoRow(
    val id: String,
    val title: String,
    val uploader: String?,
)

/** Разбор ответа поиска/плейлиста: массив items[]. */
fun parseRows(json: String): List<VideoRow> = try {
    val obj = JSONObject(json)
    val items = obj.optJSONArray("items") ?: return emptyList()
    (0 until items.length()).mapNotNull { i ->
        val it = items.getJSONObject(i)
        val videoId = it.optString("id").ifEmpty {
            it.optString("url").substringAfter("v=", "")
        }
        if (videoId.isEmpty()) null else VideoRow(
            id = videoId,
            title = it.optString("title"),
            uploader = it.optString("uploaderName").ifEmpty { null },
        )
    }
} catch (e: Exception) {
    emptyList()
}

/** Выбор URL стрима из /streams/{id}. */
fun pickStreamUrl(json: String): String? {
    val obj = JSONObject(json)
    val streams = obj.optJSONArray("videoStreams") ?: return null
    // Сначала комбинированный поток (видео+звук), иначе первый доступный
    for (i in 0 until streams.length()) {
        val s = streams.getJSONObject(i)
        if (!s.optBoolean("videoOnly", true)) return s.optString("url")
    }
    return if (streams.length() > 0) streams.getJSONObject(0).optString("url") else null
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        uniffiEnsureInitialized()
        setContent { MaterialTheme { YtApp() } }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun YtApp() {
    val scope = rememberCoroutineScope()
    var tab by remember { mutableStateOf(0) }
    var query by remember { mutableStateOf("") }
    var rows by remember { mutableStateOf<List<VideoRow>>(emptyList()) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var playingUrl by remember { mutableStateOf<String?>(null) }

    val baseUrl = "https://pipedapi.kavin.rocks"

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("ytclient", Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
            Text(
                if (ProxyManager.isRunning()) "proxy: on" else "proxy: off",
                style = MaterialTheme.typography.bodySmall,
            )
        }

        TabRow(selectedTabIndex = tab) {
            Tab(tab == 0, { tab = 0 }, { Text("Поиск") })
            Tab(tab == 1, { tab = 1 }, { Text("Тренды") })
        }

        when (tab) {
            0 -> SearchScreen(baseUrl, query, { query = it }, { rows = it }, { error = it }, { busy = it }, { playingUrl = it })
            1 -> TrendingScreen(baseUrl, { rows = it }, { error = it }, { busy = it }, { playingUrl = it })
        }

        error?.let {
            Text(it, color = MaterialTheme.colorScheme.error, Modifier.padding(8.dp))
        }

        if (busy) {
            LinearProgressIndicator(Modifier.fillMaxWidth())
        }
    }

    playingUrl?.let { PlayerDialog(url = it, onDismiss = { playingUrl = null }) }
}

@Composable
fun SearchScreen(
    baseUrl: String,
    query: String,
    onQueryChange: (String) -> Unit,
    onRows: (List<VideoRow>) -> Unit,
    onError: (String?) -> Unit,
    onBusy: (Boolean) -> Unit,
    onPlay: (String) -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        OutlinedTextField(
            value = query,
            onValueChange = onQueryChange,
            label = { Text("Поиск видео") },
            modifier = Modifier.fillMaxWidth().padding(8.dp),
        )
        Button(
            onClick = {
                onBusy(true)
                scopeLaunch {
                    val json = searchVideos(baseUrl, query)
                    onRows(parseRows(json))
                    onBusy(false)
                }
            },
            Modifier.align(Alignment.CenterHorizontally).padding(8.dp),
        ) {
            Text("Найти")
        }
        VideoList(rows, onPlay)
    }
}

@Composable
fun TrendingScreen(baseUrl: String, onRows: (List<VideoRow>) -> Unit, onError: (String?) -> Unit, onBusy: (Boolean) -> Unit, onPlay: (String) -> Unit) {
    LaunchedEffect(baseUrl) {
        onBusy(true)
        try {
            val json = withContext(Dispatchers.IO) { trendingVideos(baseUrl, "RU") }
            onRows(parseRows(json))
        } catch (e: Exception) {
            onError(e.message ?: e.toString())
        }
        onBusy(false)
    }
    VideoList(rows, onPlay)
}

@Composable
fun PlayerDialog(url: String, onDismiss: () -> Unit) {
    val context = LocalContext.current
    val player = remember {
        ExoPlayer.Builder(context)
            .build()
            .apply {
                setMediaItem(androidx.media3.common.MediaItem.fromUri(url))
                prepare()
                playWhenReady = true
            }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            TextButton(onClick = {
                player.release()
                onDismiss()
            }) { Text("Закрыть") }
        },
        text = {
            AndroidView(
                factory = { ctx -> PlayerView(ctx) },
                update = { view -> view.player = player },
                modifier = Modifier.fillMaxWidth().height(220.dp),
            )
        },
    )
}

@Composable
fun VideoList(rows: List<VideoRow>, onPlay: (String) -> Unit) {
    LazyColumn {
        items(rows) { row ->
            Column(
                Modifier.fillMaxWidth()
                    .clickable { onPlay(row.id) }
                    .padding(12.dp),
            ) {
                Text(row.title, style = MaterialTheme.typography.bodyLarge)
                Text(row.uploader ?: "", style = MaterialTheme.typography.bodySmall)
            }
        }
    }
}

fun scopeLaunch(block: suspend () -> Unit) {
    kotlinx.coroutines.CoroutineScope(Dispatchers.Main).launch { block() }
}
