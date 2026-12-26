plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

val discordSdkAar = file("libs/discord_partner_sdk.aar")

android {
    namespace = "app.tauri.discordpresence"
    compileSdk = 35

    defaultConfig {
        minSdk = 24
        consumerProguardFiles("consumer-rules.pro")
        externalNativeBuild {
            cmake {
                cppFlags += "-std=c++20"
            }
        }
    }

    buildFeatures {
        prefab = true
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
}

dependencies {
    implementation(project(":tauri-android"))
    if (discordSdkAar.exists()) {
        implementation(files(discordSdkAar))
    }
}
