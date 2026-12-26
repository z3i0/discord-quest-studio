#include <jni.h>
#include <android/log.h>

#include <atomic>
#include <chrono>
#include <future>
#include <memory>
#include <mutex>
#include <string>
#include <thread>

#ifndef DQS_WITH_DISCORD_SDK
#define DQS_WITH_DISCORD_SDK 0
#endif

#if DQS_WITH_DISCORD_SDK
#define DISCORDPP_IMPLEMENTATION
#include "discordpp.h"
#endif

namespace {
constexpr const char* kTag = "DiscordQuestPresence";

#if DQS_WITH_DISCORD_SDK
std::mutex g_client_mutex;
std::shared_ptr<discordpp::Client> g_client;
std::atomic<bool> g_callback_pump_running{false};
std::thread g_callback_thread;

std::string ToString(JNIEnv* env, jstring input) {
    if (!input) return {};
    const char* chars = env->GetStringUTFChars(input, nullptr);
    if (!chars) return {};
    std::string value(chars);
    env->ReleaseStringUTFChars(input, chars);
    return value;
}

void StartCallbackPump() {
    if (g_callback_pump_running.exchange(true)) return;
    g_callback_thread = std::thread([] {
        while (g_callback_pump_running.load()) {
            discordpp::RunCallbacks();
            std::this_thread::sleep_for(std::chrono::milliseconds(10));
        }
    });
}
#endif
} // namespace

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeIsAvailable(
    JNIEnv*, jobject) {
#if DQS_WITH_DISCORD_SDK
    return JNI_TRUE;
#else
    return JNI_FALSE;
#endif
}

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeIsInitialized(
    JNIEnv*, jobject) {
#if DQS_WITH_DISCORD_SDK
    std::lock_guard<std::mutex> lock(g_client_mutex);
    return g_client ? JNI_TRUE : JNI_FALSE;
#else
    return JNI_FALSE;
#endif
}

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeInitialize(
    JNIEnv*, jobject, jlong application_id) {
#if DQS_WITH_DISCORD_SDK
    if (application_id <= 0) return JNI_FALSE;

    {
        std::lock_guard<std::mutex> lock(g_client_mutex);
        if (g_client) {
            return JNI_TRUE;
        }

        g_client = std::make_shared<discordpp::Client>();
        g_client->SetApplicationId(static_cast<uint64_t>(application_id));
    }

    StartCallbackPump();
    __android_log_print(ANDROID_LOG_INFO, kTag, "Discord Social SDK initialized.");
    return JNI_TRUE;
#else
    (void)application_id;
    return JNI_FALSE;
#endif
}

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeUpdatePresence(
    JNIEnv* env,
    jobject,
    jstring app_name,
    jint activity_type,
    jstring details,
    jstring state,
    jlong start_timestamp,
    jlong end_timestamp,
    jstring large_image,
    jstring large_image_text,
    jstring small_image,
    jstring small_image_text,
    jstring party_id,
    jint party_size,
    jint party_max,
    jint party_privacy,
    jstring button_1_label,
    jstring button_1_url,
    jstring button_2_label,
    jstring button_2_url) {
#if DQS_WITH_DISCORD_SDK
    std::shared_ptr<discordpp::Client> client;
    {
        std::lock_guard<std::mutex> lock(g_client_mutex);
        client = g_client;
    }
    if (!client) return JNI_FALSE;

    discordpp::Activity activity;
    if (activity_type < 0 || activity_type > 6) return JNI_FALSE;
    activity.SetType(static_cast<discordpp::ActivityTypes>(activity_type));

    const auto name = ToString(env, app_name);
    const auto detail_text = ToString(env, details);
    const auto state_text = ToString(env, state);
    if (!name.empty()) activity.SetName(name);
    if (!detail_text.empty()) activity.SetDetails(detail_text);
    if (!state_text.empty()) activity.SetState(state_text);

    if (start_timestamp > 0 || end_timestamp > 0) {
        discordpp::ActivityTimestamps timestamps;
        if (start_timestamp > 0) timestamps.SetStart(start_timestamp);
        if (end_timestamp > 0) timestamps.SetEnd(end_timestamp);
        activity.SetTimestamps(timestamps);
    }

    const auto large_key = ToString(env, large_image);
    const auto large_text = ToString(env, large_image_text);
    const auto small_key = ToString(env, small_image);
    const auto small_text = ToString(env, small_image_text);
    if (!large_key.empty() || !small_key.empty()) {
        discordpp::ActivityAssets assets;
        if (!large_key.empty()) assets.SetLargeImage(large_key);
        if (!large_text.empty()) assets.SetLargeText(large_text);
        if (!small_key.empty()) assets.SetSmallImage(small_key);
        if (!small_text.empty()) assets.SetSmallText(small_text);
        activity.SetAssets(assets);
    }

    const auto party = ToString(env, party_id);
    if (!party.empty() && party_size > 0 && party_max >= party_size) {
        discordpp::ActivityParty party_info;
        party_info.SetId(party);
        party_info.SetCurrentSize(static_cast<uint32_t>(party_size));
        party_info.SetMaxSize(static_cast<int32_t>(party_max));
        party_info.SetPrivacy(party_privacy == 1
            ? discordpp::ActivityPartyPrivacy::Public
            : discordpp::ActivityPartyPrivacy::Private);
        activity.SetParty(party_info);
    }

    const auto label_1 = ToString(env, button_1_label);
    const auto url_1 = ToString(env, button_1_url);
    if (!label_1.empty() && !url_1.empty()) {
        discordpp::ActivityButton button;
        button.SetLabel(label_1);
        button.SetUrl(url_1);
        activity.AddButton(button);
    }

    const auto label_2 = ToString(env, button_2_label);
    const auto url_2 = ToString(env, button_2_url);
    if (!label_2.empty() && !url_2.empty()) {
        discordpp::ActivityButton button;
        button.SetLabel(label_2);
        button.SetUrl(url_2);
        activity.AddButton(button);
    }

    auto result_promise = std::make_shared<std::promise<bool>>();
    auto result_future = result_promise->get_future();
    client->UpdateRichPresence(
        activity,
        [result_promise](discordpp::ClientResult result) {
            try {
                result_promise->set_value(result.Successful());
            } catch (...) {
            }
        }
    );

    if (result_future.wait_for(std::chrono::seconds(10)) != std::future_status::ready) {
        __android_log_print(ANDROID_LOG_WARN, kTag, "Rich Presence update timed out.");
        return JNI_FALSE;
    }
    return result_future.get() ? JNI_TRUE : JNI_FALSE;
#else
    (void)env; (void)app_name; (void)activity_type; (void)details; (void)state;
    (void)start_timestamp; (void)end_timestamp; (void)large_image;
    (void)large_image_text; (void)small_image; (void)small_image_text;
    (void)party_id; (void)party_size; (void)party_max; (void)party_privacy;
    (void)button_1_label; (void)button_1_url; (void)button_2_label; (void)button_2_url;
    return JNI_FALSE;
#endif
}

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeClearPresence(
    JNIEnv*, jobject) {
#if DQS_WITH_DISCORD_SDK
    std::shared_ptr<discordpp::Client> client;
    {
        std::lock_guard<std::mutex> lock(g_client_mutex);
        client = g_client;
    }
    if (!client) return JNI_FALSE;
    client->ClearRichPresence();
    return JNI_TRUE;
#else
    return JNI_FALSE;
#endif
}

extern "C" JNIEXPORT jboolean JNICALL
Java_app_tauri_discordpresence_DiscordPresencePlugin_nativeShutdown(
    JNIEnv*, jobject) {
#if DQS_WITH_DISCORD_SDK
    g_callback_pump_running.store(false);
    if (g_callback_thread.joinable()) g_callback_thread.join();
    std::lock_guard<std::mutex> lock(g_client_mutex);
    if (g_client) g_client->ClearRichPresence();
    g_client.reset();
    return JNI_TRUE;
#else
    return JNI_FALSE;
#endif
}
