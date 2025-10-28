#[cfg(feature = "cpp")]
#[cfg(not(target_os = "macos"))]
fn main() {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .flag("-std=c++11")
        .file("src/esaxx.cpp")
        .include("src");

    // ========== BEGIN PATCH FOR KOKORO ONNX RUNTIME ==========
    // Force dynamic runtime (/MD) on Windows MSVC for compatibility with ONNX Runtime
    #[cfg(all(target_os = "windows", target_env = "msvc"))]
    {
        build.flag("/MD");
        println!("cargo:warning=🔧 esaxx-rs: Using /MD runtime for ONNX Runtime compatibility");
    }

    #[cfg(not(all(target_os = "windows", target_env = "msvc")))]
    {
        build.static_crt(true);
    }
    // ========== END PATCH ==========

    build.compile("esaxx");
}

#[cfg(feature = "cpp")]
#[cfg(target_os = "macos")]
fn main() {
    cc::Build::new()
        .cpp(true)
        .flag("-std=c++11")
        .flag("-stdlib=libc++")
        .static_crt(true)
        .file("src/esaxx.cpp")
        .include("src")
        .compile("esaxx");
}

#[cfg(not(feature = "cpp"))]
fn main() {}
