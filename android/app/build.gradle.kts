plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

val uiDir = rootProject.file("../ui")
val assetsDir = file("src/main/assets")

val bundleUi by tasks.registering {
    description = "Inlines ui/ into a single self-contained index.html asset"
    inputs.dir(uiDir)
    outputs.dir(assetsDir)

    doLast {
        assetsDir.mkdirs()
        val template = File(uiDir, "index.html").readText()
        val html =
            template
                .replace("/*__STYLE__*/", File(uiDir, "style.css").readText())
                .replace("/*__HLS__*/", File(uiDir, "vendor/hls.min.js").readText())
                .replace("/*__APP__*/", File(uiDir, "app.js").readText())
        File(assetsDir, "index.html").writeText(html)
    }
}

tasks.named("preBuild") { dependsOn(bundleUi) }

android {
    namespace = "ai.capy.shorts"
    compileSdk = 35

    defaultConfig {
        applicationId = "ai.capy.shorts"
        minSdk = 24
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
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
}
