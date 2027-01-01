plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

val tgApiId = (project.findProperty("TG_API_ID") as String?)
    ?.trim()
    ?.takeIf { it.isNotEmpty() }
    ?: "38561070"

val tgApiHash = (project.findProperty("TG_API_HASH") as String?)
    ?.trim()
    ?.takeIf { it.isNotEmpty() }
    ?: "3b9eb5a47582ea2cd2c4e15588ab41e3"

android {
    namespace = "com.example.tgrust"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.example.tgrust"
        minSdk = 27
        targetSdk = 35
        versionCode = 1
        versionName = "0.5.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a")
        }

        buildConfigField("int", "TG_API_ID", tgApiId)
        buildConfigField("String", "TG_API_HASH", "\"$tgApiHash\"")
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2024.12.01"))
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
}
