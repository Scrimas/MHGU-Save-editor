import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// The editor itself: libmhgu_editor.so (app/gui, feature "phone"), and Api.kt, which its build
// makes from the interface's definition (app/gui/bridge.rs).
val cargoVersion = rootDir.resolve("../Cargo.toml").readLines().first { it.startsWith("version = ") }.substringAfter('"').substringBefore('"')

// arm64 phones; -Pabi=x86_64 for the emulator
val abi = providers.gradleProperty("abi").getOrElse("arm64-v8a")

android {
    namespace = "io.github.scrimas.mhgusaveeditor"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    buildToolsVersion = "37.0.0"

    defaultConfig {
        applicationId = "io.github.scrimas.mhgusaveeditor"
        minSdk = 29
        targetSdk = 37
        // Z.X.Y as ZXXYY (3.3.0 -> 30300), growing with every release
        versionCode = cargoVersion.split('.').fold(0) { n, part -> n * 100 + part.toInt() }
        versionName = cargoVersion
        ndk.abiFilters += abi
    }

    // the release key (packaging/make-apk-key.sh), from the environment: without it the
    // release build stays unsigned
    val key = providers.environmentVariable("MHGU_APK_KEYSTORE").orNull?.let { path ->
        signingConfigs.create("release") {
            storeFile = file(path)
            storeType = "PKCS12"
            storePassword = providers.environmentVariable("MHGU_APK_KEYSTORE_PASS").orNull
            keyAlias = "mhgu"
            keyPassword = storePassword
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = key
        }
        debug {
            // beside the released app: Android refuses a debug-signed build over it, and
            // uninstalling it first would take its snapshots and settings with it
            applicationIdSuffix = ".test"
            resValue("string", "app_name", "MHGU Editor test")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    buildFeatures {
        compose = true
        resValues = true
    }
    // (the languages are the editor's own catalogs, app/gui/lang)
    androidResources.localeFilters += "en"
    packaging.resources.excludes += setOf("META-INF/*.version", "META-INF/**/LICENSE.txt", "kotlin/**", "DebugProbesKt.bin")
    dependenciesInfo.includeInApk = false
}

kotlin.compilerOptions.optIn.addAll(
    "androidx.compose.foundation.ExperimentalFoundationApi",
    "androidx.compose.material3.ExperimentalMaterial3Api",
    "androidx.compose.material3.ExperimentalMaterial3ExpressiveApi",
)

/** Builds the Rust side with the NDK's clang; cargo itself knows what is out of date. */
abstract class Cargo @Inject constructor(private val exec: ExecOperations, private val files: FileSystemOperations) : DefaultTask() {
    @get:Input abstract val abi: Property<String>
    @get:Input abstract val release: Property<Boolean>
    @get:Internal abstract val workspace: DirectoryProperty
    @get:Internal abstract val sdk: DirectoryProperty
    @get:OutputDirectory abstract val libs: DirectoryProperty
    @get:OutputDirectory abstract val kotlin: DirectoryProperty

    init {
        outputs.upToDateWhen { false }
    }

    @TaskAction
    fun build() {
        val triple = if (abi.get() == "x86_64") "x86_64-linux-android" else "aarch64-linux-android"
        val ndk = System.getenv("ANDROID_NDK_HOME")?.let(::File)
            ?: sdk.get().dir("ndk").asFile.listFiles()?.maxByOrNull { it.name.split('.').joinToString("") { n -> n.padStart(9, '0') } }
            ?: throw GradleException("no NDK: set ANDROID_NDK_HOME, or install one with sdkmanager")
        val bin = ndk.resolve("toolchains/llvm/prebuilt/linux-x86_64/bin")
        val clang = bin.resolve("${triple}29-clang").path
        val under = triple.replace('-', '_')
        // a debug build is no use unoptimized (it reads megabytes of tables as it starts)
        val profile = if (release.get()) listOf("--release") else listOf("--config", "profile.dev.opt-level=1", "--config", "profile.dev.debug=0")
        exec.exec {
            workingDir = workspace.get().asFile
            environment("CARGO_TARGET_${under.uppercase()}_LINKER", clang)
            environment("CC_$under", clang)
            environment("AR_$under", bin.resolve("llvm-ar").path)
            environment("MHGU_KOTLIN_OUT", kotlin.get().asFile.path)
            commandLine(
                listOf("cargo", "rustc", "-p", "mhgu-editor", "--lib", "--crate-type", "cdylib", "--target", triple) +
                    listOf("--no-default-features", "--features", "phone") + profile
            )
        }
        files.sync {
            from(workspace.file("target/$triple/${if (release.get()) "release" else "debug"}/libmhgu_editor.so"))
            into(libs.dir(abi))
        }
    }
}

androidComponents {
    onVariants { variant ->
        val cargo = tasks.register<Cargo>("cargo${variant.name.replaceFirstChar(Char::uppercase)}") {
            abi.set(project.the<com.android.build.api.dsl.ApplicationExtension>().defaultConfig.ndk.abiFilters.single())
            release.set(variant.buildType == "release")
            workspace.set(rootDir.resolve(".."))
            sdk.set(sdkComponents.sdkDirectory)
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargo, Cargo::libs)
        variant.sources.kotlin?.addGeneratedSourceDirectory(cargo, Cargo::kotlin)
    }
}

dependencies {
    implementation(libs.androidx.activity.compose)
    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.compose.material3)
}
