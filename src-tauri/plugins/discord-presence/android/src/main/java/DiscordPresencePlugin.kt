package app.tauri.discordpresence

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONObject
import java.lang.reflect.Modifier

@InvokeArg
class InitializePresenceArgs {
    lateinit var applicationId: String
}

@InvokeArg
class UpdatePresenceArgs {
    lateinit var activityJson: String
}

@TauriPlugin
class DiscordPresencePlugin(private val activity: Activity) : Plugin(activity) {
    private val nativeLibraryLoaded: Boolean = try {
        System.loadLibrary("discord_quest_presence")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    }

    private external fun nativeIsAvailable(): Boolean
    private external fun nativeIsInitialized(): Boolean
    private external fun nativeInitialize(applicationId: Long): Boolean
    private external fun nativeUpdatePresence(
        appName: String,
        activityType: Int,
        details: String,
        state: String,
        startTimestamp: Long,
        endTimestamp: Long,
        largeImage: String,
        largeImageText: String,
        smallImage: String,
        smallImageText: String,
        partyId: String,
        partySize: Int,
        partyMax: Int,
        partyPrivacy: Int,
        button1Label: String,
        button1Url: String,
        button2Label: String,
        button2Url: String
    ): Boolean
    private external fun nativeClearPresence(): Boolean
    private external fun nativeShutdown(): Boolean

    private fun initializeDiscordActivity(): Boolean {
        return try {
            val sdkClass = Class.forName("com.discord.socialsdk.DiscordSocialSdkInit")
            val method = sdkClass.methods.firstOrNull {
                it.name == "setEngineActivity" &&
                    it.parameterTypes.size == 1 &&
                    Activity::class.java.isAssignableFrom(it.parameterTypes[0])
            } ?: return false

            val receiver = if (Modifier.isStatic(method.modifiers)) {
                null
            } else {
                sdkClass.fields.firstOrNull { it.name == "INSTANCE" }?.get(null)
            }
            method.invoke(receiver, activity)
            true
        } catch (_: Throwable) {
            false
        }
    }

    @Command
    fun initialize(invoke: Invoke) {
        if (!nativeLibraryLoaded || !nativeIsAvailable()) {
            invoke.reject(
                "Official Discord Social SDK Android AAR is missing. Enable the Social SDK for your Discord application, download discord_partner_sdk.aar, and place it in src-tauri/plugins/discord-presence/android/libs/."
            )
            return
        }

        if (!initializeDiscordActivity()) {
            invoke.reject(
                "Discord Social SDK Android initialization failed. Verify that the official AAR is included and Discord Android is installed."
            )
            return
        }

        try {
            val args = invoke.parseArgs(InitializePresenceArgs::class.java)
            val applicationId = args.applicationId.trim().toLongOrNull()
                ?: throw IllegalArgumentException("Invalid Discord Application ID.")
            if (applicationId <= 0) throw IllegalArgumentException("Invalid Discord Application ID.")

            val success = nativeInitialize(applicationId)
            if (success) {
                invoke.resolve(
                    JSObject()
                        .put("success", true)
                        .put("available", true)
                        .put("initialized", true)
                        .put("message", "Discord Social SDK initialized.")
                )
            } else {
                invoke.reject(
                    "Discord Social SDK initialization failed. Confirm the Application ID is registered and the Discord Android app is installed and signed in."
                )
            }
        } catch (error: Exception) {
            invoke.reject("Unable to initialize Discord Rich Presence: ${error.message}")
        }
    }

    @Command
    fun updatePresence(invoke: Invoke) {
        if (!nativeLibraryLoaded || !nativeIsAvailable() || !nativeIsInitialized()) {
            invoke.reject("Discord Rich Presence is not initialized.")
            return
        }

        try {
            val args = invoke.parseArgs(UpdatePresenceArgs::class.java)
            val config = JSONObject(args.activityJson)
            val details = config.optString("details", "")
            val state = config.optString("state", "")
            if (details.isBlank() && state.isBlank()) {
                throw IllegalArgumentException("Enter at least Details or State.")
            }

            val now = System.currentTimeMillis() / 1000L
            var startTimestamp = 0L
            var endTimestamp = 0L
            when (config.optString("timestampMode", "none")) {
                "elapsed_now" -> startTimestamp = now
                "elapsed_offset" -> {
                    val hours = config.optLong("elapsedHours", 0L).coerceAtLeast(0L)
                    val minutes = config.optLong("elapsedMinutes", 0L).coerceIn(0L, 59L)
                    startTimestamp = now - hours * 3600L - minutes * 60L
                }
                "countdown" -> {
                    val minutes = config.optLong("countdownMinutes", 1L).coerceAtLeast(1L)
                    endTimestamp = now + minutes * 60L
                }
            }

            val partyEnabled = config.optBoolean("partyEnabled", false)
            val partySize = if (partyEnabled) config.optInt("partySize", 1).coerceAtLeast(1) else 0
            val partyMax = if (partyEnabled) config.optInt("partyMax", partySize).coerceAtLeast(partySize) else 0
            val buttons = config.optJSONArray("buttons")
            val b1 = buttons?.optJSONObject(0)
            val b2 = buttons?.optJSONObject(1)

            val success = nativeUpdatePresence(
                config.optString("displayName", ""),
                config.optInt("activityKind", 0).coerceIn(0, 6),
                details,
                state,
                startTimestamp,
                endTimestamp,
                config.optString("largeImageKey", ""),
                config.optString("largeImageText", ""),
                config.optString("smallImageKey", ""),
                config.optString("smallImageText", ""),
                if (partyEnabled) config.optString("partyId", "") else "",
                partySize,
                partyMax,
                config.optInt("partyPrivacy", 0).coerceIn(0, 1),
                b1?.optString("label", "") ?: "",
                b1?.optString("url", "") ?: "",
                b2?.optString("label", "") ?: "",
                b2?.optString("url", "") ?: ""
            )

            if (success) {
                invoke.resolve(
                    JSObject()
                        .put("success", true)
                        .put("published", true)
                        .put("message", "Discord confirmed the Rich Presence update.")
                )
            } else {
                invoke.reject("Discord did not confirm the Rich Presence update.")
            }
        } catch (error: Exception) {
            invoke.reject("Unable to publish Rich Presence: ${error.message}")
        }
    }

    @Command
    fun clearPresence(invoke: Invoke) {
        if (!nativeLibraryLoaded || !nativeIsInitialized()) {
            invoke.reject("No Discord Rich Presence session is active.")
            return
        }
        if (nativeClearPresence()) {
            invoke.resolve(JSObject().put("success", true).put("cleared", true))
        } else {
            invoke.reject("Discord did not confirm that Rich Presence was cleared.")
        }
    }

    @Command
    fun getStatus(invoke: Invoke) {
        val available = nativeLibraryLoaded && nativeIsAvailable()
        val initialized = available && nativeIsInitialized()
        invoke.resolve(
            JSObject()
                .put("available", available)
                .put("initialized", initialized)
                .put("published", false)
                .put(
                    "message",
                    when {
                        !available -> "Official Discord Social SDK AAR is not configured."
                        !initialized -> "Discord Social SDK is available but not initialized."
                        else -> "Discord Social SDK is initialized."
                    }
                )
        )
    }

    @Command
    fun shutdown(invoke: Invoke) {
        if (nativeLibraryLoaded && nativeIsInitialized()) {
            nativeShutdown()
        }
        invoke.resolve(JSObject().put("success", true))
    }
}
