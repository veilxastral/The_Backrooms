import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

val keystorePropsFile = rootProject.file("keystore.properties")
val keystoreProps = Properties().apply {
    if (keystorePropsFile.exists()) {
        keystorePropsFile.inputStream().use { load(it) }
    }
}

android {
    namespace = "com.liminal.backrooms"
    compileSdk {
        version = release(37) {
            minorApiLevel = 2
        }
    }
    buildToolsVersion = "37.0.0"
    ndkVersion = "30.0.16248370"

    sourceSets {
        getByName("main") {
            manifest.srcFile("AndroidManifest.xml")
            java.directories.clear()
            kotlin.directories.clear()
            kotlin.directories.add("Source")
            res.directories.clear()
            res.directories.add("Resources")
            jniLibs.directories.clear()
            jniLibs.directories.add("Native_Libraries")
        }
    }

    defaultConfig {
        applicationId = "com.the.backrooms"
        minSdk = 30
        targetSdk = 37
        versionCode = 3
        versionName = "3.0.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "x86_64")
        }

        val googleWebClientId = ((project.findProperty("googleWebClientId") as String?) ?: "").trim().replace("\"", "")
        buildConfigField("String", "GOOGLE_WEB_CLIENT_ID", "\"$googleWebClientId\"")
    }

    signingConfigs {
        create("release") {
            val sf = System.getenv("LIMINAL_KEYSTORE") ?: keystoreProps.getProperty("storeFile")
            if (sf != null) {
                storeFile = file(sf)
                storeType = System.getenv("LIMINAL_STORE_TYPE") ?: keystoreProps.getProperty("storeType", "PKCS12")
                storePassword = System.getenv("LIMINAL_STORE_PASS") ?: keystoreProps.getProperty("storePassword")
                keyAlias = System.getenv("LIMINAL_KEY_ALIAS") ?: keystoreProps.getProperty("keyAlias")
                keyPassword = System.getenv("LIMINAL_KEY_PASS") ?: keystoreProps.getProperty("keyPassword")
                enableV1Signing = true
                enableV2Signing = true
                enableV3Signing = true
            }
        }
    }

    buildTypes {
        release {
            val relSign = signingConfigs.getByName("release")
            if (relSign.storeFile?.exists() == true) {
                signingConfig = relSign
            }
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "Proguard_Rules.pro"
            )
        }
        debug {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.20.0")
    implementation("androidx.activity:activity-compose:1.13.1")
    implementation("androidx.credentials:credentials:1.6.0")
    implementation("androidx.credentials:credentials-play-services-auth:1.6.0")
    implementation("com.google.android.libraries.identity.googleid:googleid:1.2.1")

    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-graphics")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.material:material-icons-extended")

    debugImplementation("androidx.compose.ui:ui-tooling")
}
