package ru.ytclient

import android.content.Context
import java.io.File
import java.net.InetSocketAddress
import java.net.Socket

/// Запуск и остановка byedpi (ciadpi) как дочернего процесса приложения.
object ProxyManager {
    const val PORT = 1080
    const val HOST = "127.0.0.1"

    private var process: Process? = null

    fun binaryPath(context: Context): String =
        File(context.applicationInfo.nativeLibraryDir, "libciadpi.so").absolutePath

    fun isRunning(): Boolean = process?.isAlive == true

    /// Запускает прокси с указанными аргументами стратегии (например, из proxyArgs FFI).
    fun start(context: Context, strategyArgs: List<String>): Boolean {
        if (isRunning()) return true
        val args = mutableListOf("-i", HOST, "-p", PORT.toString())
        args.addAll(strategyArgs)
        process = ProcessBuilder(listOf(binaryPath(context)) + args)
            .redirectErrorStream(true)
            .start()
        return waitPort(timeoutMs = 3000)
    }

    fun stop() {
        process?.destroy()
        process = null
    }

    /// Ждёт готовности порта прокси.
    fun waitPort(timeoutMs: Long): Boolean {
        val deadline = System.currentTimeMillis() + timeoutMs
        while (System.currentTimeMillis() < deadline) {
            try {
                Socket().use { s ->
                    s.connect(InetSocketAddress(HOST, PORT), 200)
                    return true
                }
            } catch (_: Exception) {
                Thread.sleep(50)
            }
        }
        return false
    }
}

