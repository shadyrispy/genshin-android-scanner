plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}
android {
    namespace = "com.genshin.scanner"
    compileSdk = 34
    defaultConfig {
        applicationId = "com.genshin.scanner"
        minSdk = 30
        targetSdk = 34
        versionCode = 1
        versionName = "0.1.0"
        ndk { abiFilters += "arm64-v8a" }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    sourceSets {
        getByName("main") { jniLibs.srcDirs("src/main/jniLibs") }
    }
}
dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.constraintlayout:constraintlayout:2.1.4")
    implementation("com.microsoft.onnxruntime:onnxruntime-android:1.27.0")
    // BoltFFI 生成的 Kotlin 绑定不需要额外运行时依赖（JNI 直接调用）
    // .so 和 .kt 文件由 boltffi build android + boltffi generate kotlin 产出
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.8.1")
}