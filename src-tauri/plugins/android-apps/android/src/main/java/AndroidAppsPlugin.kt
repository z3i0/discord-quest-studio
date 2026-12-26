package app.tauri.androidapps

import android.app.Activity
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import org.json.JSONArray
import org.json.JSONObject

@InvokeArg
class LaunchAppArgs {
    lateinit var packageName: String
}

@TauriPlugin
class AndroidAppsPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun listLaunchableApps(invoke: Invoke) {
        try {
            val packageManager = activity.packageManager
            val launcherIntent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)

            val resolved = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                packageManager.queryIntentActivities(
                    launcherIntent,
                    PackageManager.ResolveInfoFlags.of(PackageManager.MATCH_ALL.toLong())
                )
            } else {
                @Suppress("DEPRECATION")
                packageManager.queryIntentActivities(launcherIntent, PackageManager.MATCH_ALL)
            }

            val appsByPackage = linkedMapOf<String, JSONObject>()
            for (entry in resolved) {
                val info = entry.activityInfo ?: continue
                val packageName = info.packageName ?: continue
                if (packageName == activity.packageName || appsByPackage.containsKey(packageName)) continue

                val label = entry.loadLabel(packageManager)?.toString()?.trim().orEmpty()
                val appInfo = info.applicationInfo
                val isSystem = (appInfo.flags and ApplicationInfo.FLAG_SYSTEM) != 0

                appsByPackage[packageName] = JSONObject()
                    .put("packageName", packageName)
                    .put("appName", label.ifBlank { packageName })
                    .put("isSystemApp", isSystem)
            }

            val appArray = JSONArray()
            appsByPackage.values.sortedBy { it.optString("appName").lowercase() }
                .forEach { appArray.put(it) }

            invoke.resolve(JSObject().put("apps", appArray))
        } catch (error: Exception) {
            invoke.reject("Unable to enumerate launchable Android applications: ${error.message}")
        }
    }

    @Command
    fun launchApp(invoke: Invoke) {
        try {
            val args = invoke.parseArgs(LaunchAppArgs::class.java)
            val packageName = args.packageName.trim()
            val launchIntent = activity.packageManager.getLaunchIntentForPackage(packageName)
                ?: throw IllegalArgumentException("No launchable activity is available for this package.")

            launchIntent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            activity.startActivity(launchIntent)
            invoke.resolve(JSObject().put("success", true))
        } catch (error: Exception) {
            invoke.reject("Unable to launch Android application: ${error.message}")
        }
    }
}
