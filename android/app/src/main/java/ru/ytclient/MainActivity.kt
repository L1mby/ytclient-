package ru.ytclient

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.media3.common.MediaItem
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.ProgressiveMediaSource
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.okhttp.OkHttpDataSource
import androidx.media3.ui.PlayerView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import org.json.JSONObject
import uniffi.ytcore.*

/** Конфиг прокси по умолчанию: стратегия split-3 (подходит большинству провайдеров). */
private const val DEFAULT_PROXY_CONFIG_JSON =
    """{"listenIp":"127.0.0.1","listenPort":1080,"strategy":{"name":"split-3","mode":"split","splitPositions":[3],"ttl":8,"fakePackets":true}}"""
private val DEFAULT_STRATEGY_ARGS = listOf("--split", "3")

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

@Composable
fun YtApp() {
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    var tab by remember { mutableStateOf(0) }
    var query by remember { mutableStateOf("") }
    var rows by remember { mutableStateOf<List<VideoRow>>(emptyList()) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var playingUrl by remember { mutableStateOf<String?>(null) }
    var proxyOn by remember { mutableStateOf(ProxyManager.isRunning()) }

    val baseUrl = "https://pipedapi.kavin.rocks"

    // Автозапуск обхода DPI при старте приложения
    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            val args = runCatching {
                proxyArgs(DEFAULT_PROXY_CONFIG_JSON)
            }.getOrDefault(DEFAULT_STRATEGY_ARGS)
            ProxyManager.start(context, args)
            proxyOn = ProxyManager.isRunning()
        }
    }

    fun doSearch() {
        busy = true; error = null
        scope.launch(Dispatchers.IO) {
            try {
                val json = searchVideos(baseUrl, query)
                val parsed = parseRows(json)
                withContext(Dispatchers.Main) { rows = parsed; busy = false }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) { error = e.message ?: e.toString(); busy = false }
            }
        }
    }

    fun play(id: String) {
        busy = true; error = null
        scope.launch(Dispatchers.IO) {
            try {
                val json = getVideoDetails(baseUrl, id)
                val url = pickStreamUrl(json)
                withContext(Dispatchers.Main) {
                    busy = false
                    if (url != null) playingUrl = url else error = "Нет доступных стримов"
                }
            } catch (e: Exception) {
                withContext(Dispatchers.Main) { error = e.message ?: e.toString(); busy = false }
            }
        }
    }

    // Загрузка трендов при первом открытии вкладки
    LaunchedEffect(tab) {
        if (tab == 1 && rows.isEmpty()) {
            busy = true; error = null
            try {
                val json = withContext(Dispatchers.IO) { trendingVideos(baseUrl, "RU") }
                rows = parseRows(json)
            } catch (e: Exception) {
                error = e.message ?: e.toString()
            }
            busy = false
        }
    }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("ytclient", Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
            Text(
                if (proxyOn) "proxy: on" else "proxy: off",
                style = MaterialTheme.typography.bodySmall,
            )
        }

        TabRow(selectedTabIndex = tab) {
            Tab(selected = tab == 0, onClick = { tab = 0 }, text = { Text("Поиск") })
            Tab(selected = tab == 1, onClick = { tab = 1 }, text = { Text("Тренды") })
        }

        if (tab == 0) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                label = { Text("Поиск видео") },
                modifier = Modifier.fillMaxWidth().padding(8.dp),
            )
            Button(
                onClick = { doSearch() },
                modifier = Modifier.align(Alignment.CenterHorizontally).padding(8.dp),
            ) {
                Text("Найти")
            }
        }

        if (busy) {
            LinearProgressIndicator(Modifier.fillMaxWidth())
        }

        error?.let { err ->
            Text(
                text = err,
                color = MaterialTheme.colorScheme.error,
                modifier = Modifier.padding(8.dp),
            )
        }

        VideoList(rows) { id -> play(id) }
    }

    playingUrl?.let { url ->
        PlayerDialog(url = url, onDismiss = { playingUrl = null })
    }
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

@Composable
fun PlayerDialog(url: String, onDismiss: () -> Unit) {
    val context = LocalContext.current
    val player = remember(url) {
        // Весь медиатрафик идёт через локальный SOCKS-прокси byedpi
        val proxyClient = OkHttpClient.Builder()
            .proxy(java.net.Proxy(java.net.Proxy.Type.SOCKS, java.net.InetSocketAddress("127.0.0.1", 1080)))
            .build()
        val factory = DefaultDataSource.Factory(
            context,
            OkHttpDataSource.Factory(proxyClient),
        )
        ExoPlayer.Builder(context).build().apply {
            setMediaSource(
                ProgressiveMediaSource.Factory(factory)
                    .createMediaSource(MediaItem.fromUri(url))
            )
            prepare()
            playWhenReady = true
        }
    }

    AlertDialog(
        onDismissRequest = {
            player.release()
            onDismiss()
        },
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
