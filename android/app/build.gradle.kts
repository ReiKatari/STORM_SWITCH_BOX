import org.gradle.api.GradleException
import java.io.FileInputStream
import java.util.Properties
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val stormSigningProps = Properties().apply {
    val propsPath = System.getenv("STORM_SIGNING_PROPS")
        ?: (project.findProperty("stormSigningProps") as? String)
        ?: "F:/STORM ALL PROJECTS/.storm-secrets/storm_signing.properties"
    val secretsFile = file(propsPath)
    if (secretsFile.exists()) {
        FileInputStream(secretsFile).use { load(it) }
    }
}

android {
    namespace = "com.storm.switchbox"
    compileSdk = 36

    buildFeatures {
        buildConfig = true
    }

    defaultConfig {
        applicationId = "com.storm.switchbox"
        targetSdk = 36
        minSdk = 21
        versionCode = 11000
        versionName = "11.0.0"
    }

    signingConfigs {
        create("stormUnifiedRelease") {
            val certPath = stormSigningProps.getProperty("STORM_CERT_FILE") ?: System.getenv("STORM_CERT_FILE")
            val storePass = stormSigningProps.getProperty("STORM_CERT_PASSWORD") ?: System.getenv("STORM_CERT_PASSWORD")
            val alias = stormSigningProps.getProperty("STORM_KEY_ALIAS") ?: System.getenv("STORM_KEY_ALIAS")
            val keyPass = stormSigningProps.getProperty("STORM_KEY_PASSWORD") ?: System.getenv("STORM_KEY_PASSWORD")
            val isReleaseRequested = gradle.startParameter.taskNames.any {
                it.contains("Release", ignoreCase = true) || it.equals("build", ignoreCase = true)
            }
            val certFile = certPath?.takeIf { it.isNotBlank() }?.let { file(it) }
            val hasCreds = !storePass.isNullOrBlank() && !alias.isNullOrBlank() && !keyPass.isNullOrBlank()
            if (certFile != null && certFile.exists() && hasCreds) {
                storeFile = certFile
                storePassword = storePass
                keyAlias = alias
                keyPassword = keyPass
                enableV1Signing = true
                enableV2Signing = true
                enableV3Signing = true
            } else if (isReleaseRequested) {
                throw GradleException("Release keystore or signing credentials missing: ${certPath ?: "<unset>"}")
            }
        }
    }

    flavorDimensions += "edition"
    productFlavors {
        create("modern") {
            dimension = "edition"
            minSdk = 26
            ndk {
                abiFilters += listOf("arm64-v8a", "x86_64")
            }
        }
        create("legacy") {
            dimension = "edition"
            minSdk = 21
            ndk {
                abiFilters += listOf("armeabi-v7a", "x86")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            isShrinkResources = false
            signingConfig = signingConfigs.getByName("stormUnifiedRelease")
        }
        debug {
            signingConfig = signingConfigs.getByName("stormUnifiedRelease")
        }
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("org.libtorrent4j:libtorrent4j:2.1.0-31")
    add("modernImplementation", "org.libtorrent4j:libtorrent4j-android-arm64:2.1.0-31")
    add("modernImplementation", "org.libtorrent4j:libtorrent4j-android-x86_64:2.1.0-31")
    add("legacyImplementation", "org.libtorrent4j:libtorrent4j-android-arm:2.1.0-31")
    add("legacyImplementation", "org.libtorrent4j:libtorrent4j-android-x86:2.1.0-31")
    implementation("com.github.omicronapps:7-Zip-JBinding-4Android:Release-16.02-2.02")
}
