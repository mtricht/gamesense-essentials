package eu.tricht.gamesense.events

import java.nio.file.Files

/**
 * Reads only Mystify's current Windows media session. The existing player
 * detection remains the fallback for every other supported music player.
 */
object MystifyMediaProvider {
    private const val PLAYBACK_STATUS_PLAYING = 4
    private val delimiter = '\u001f'
    @Volatile private var loadAttempted = false
    @Volatile private var nativeLoaded = false

    @Synchronized
    private fun ensureNativeLibraryLoaded() {
        if (loadAttempted) return
        loadAttempted = true

        try {
            val library = javaClass.getResourceAsStream("/gamesense_smtc.dll") ?: return
            val extracted = Files.createTempFile("gamesense-smtc-", ".dll")
            library.use { input ->
                Files.newOutputStream(extracted).use { output -> input.copyTo(output) }
            }
            extracted.toFile().deleteOnExit()
            System.load(extracted.toAbsolutePath().toString())
            nativeLoaded = true
        } catch (error: Exception) {
            System.err.println("Mystify SMTC integration unavailable: ${error.message}")
        } catch (error: UnsatisfiedLinkError) {
            System.err.println("Mystify SMTC native library could not be loaded: ${error.message}")
        }
    }

    fun getCurrentSong(): String? {
        ensureNativeLibraryLoaded()
        if (!nativeLoaded) return null

        return try {
            val source = MystifySmtcBridge.getSourceAppId()
            if (!source.contains("mystify", ignoreCase = true)) return null
            if (MystifySmtcBridge.getPlaybackStatus() != PLAYBACK_STATUS_PLAYING) return null

            val metadata = MystifySmtcBridge.getSmtcInfo()
            val separator = metadata.indexOf(delimiter)
            if (separator <= 0 || separator == metadata.lastIndex) return null

            val title = metadata.substring(0, separator).trim()
            val artist = metadata.substring(separator + 1).trim()
            if (title.isEmpty() || artist.isEmpty()) null else "$artist - $title"
        } catch (error: UnsatisfiedLinkError) {
            System.err.println("Mystify SMTC query failed: ${error.message}")
            null
        } catch (error: Exception) {
            System.err.println("Mystify SMTC query failed: ${error.message}")
            null
        }
    }
}
