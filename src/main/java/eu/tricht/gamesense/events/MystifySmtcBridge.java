package eu.tricht.gamesense.events;

/**
 * JNI entry points for the Windows Global System Media Transport Controls API.
 * The native library is loaded by MystifyMediaProvider after it is extracted
 * from the application resources.
 */
public final class MystifySmtcBridge {
    private MystifySmtcBridge() {}

    public static native String getSmtcInfo();
    public static native int getPlaybackStatus();
    public static native String getSourceAppId();
}
