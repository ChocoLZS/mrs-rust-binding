// my_rust_mrs_app/build.rs
use std::env;
use std::path::PathBuf;

fn main() {
    // --- 1. 确定路径 ---
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mrs_ffi_dir = manifest_dir.join("mrs_ffi");

    // MRS_2_0_0 目录路径: 优先从环境变量 MRS_2_0_0_DIR 获取，否则假定为 Rust 项目的同级目录
    let mrs_base_dir_default = manifest_dir.join("../mrs");
    let mrs_base_dir = env::var("MRS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| mrs_base_dir_default);

    if !mrs_base_dir.is_dir() {
        panic!(
            "MRS_2_0_0 directory not found at {:?}. \
             Please set the MRS_DIR environment variable, \
             or ensure mrs_2.0.0 is a sibling to the Rust project directory.",
            mrs_base_dir
        );
    }

    // --- 2. 获取构建 MRS 所需的环境变量 ---
    // 这些变量的命名和值需要与您 mrs_2.0.0/library/ 下的目录结构和 cmake.sh 脚本的逻辑匹配
    let mrs_platform_type = env::var("MRS_PLATFORM_TYPE")
        .expect("Environment variable MRS_PLATFORM_TYPE must be set (e.g., linux, mac, windows)");
    let mrs_platform_version = env::var("MRS_PLATFORM_VERSION")
        .expect("Environment variable MRS_PLATFORM_VERSION must be set (e.g., ubuntu16_5.4.0 for Linux, or MSVS version like 2017 for Windows)");
    let mrs_deps_project_name = env::var("MRS_DEPS_PROJECT_NAME")
        .unwrap_or_else(|_| "enet_uv_openssl_1.1.1".to_string());

    // --- 3. 配置 CMake 来构建 mrs_ffi 静态库 ---
    let mut cmake_cfg = cmake::Config::new(mrs_ffi_dir.clone());

    cmake_cfg
        .define("MRS_DIR_CMAKE", mrs_base_dir.as_os_str())
        .define("MRS_PLATFORM_TYPE", &mrs_platform_type)
        .define("MRS_PLATFORM_VERSION", &mrs_platform_version)
        .define("MRS_DEPS_PROJECT_NAME", &mrs_deps_project_name);

    //特定于 Windows 的变量
    let mrs_library_path_segment: PathBuf;
    let mrs_room_library_path_segment: PathBuf;

    if mrs_platform_type == "windows" {
        let msvs_runtime = env::var("MRS_MSVS_RUNTIME").expect("MRS_MSVS_RUNTIME must be set for Windows (e.g., MTd, MD, etc.)");
        let msvs_arch = env::var("MRS_MSVS_ARCH").expect("MRS_MSVS_ARCH must be set for Windows (e.g., Win32, x64)");
        let msvs_configuration = env::var("MRS_MSVS_CONFIGURATION").expect("MRS_MSVS_CONFIGURATION must be set for Windows (e.g., Debug, Release)");

        cmake_cfg
            .define("MRS_MSVS_RUNTIME", &msvs_runtime)
            .define("MRS_MSVS_ARCH", &msvs_arch)
            .define("MRS_MSVS_CONFIGURATION", &msvs_configuration);
        
        mrs_library_path_segment = PathBuf::from("mrs/library/mrs")
            .join(&mrs_platform_type)
            .join(&mrs_deps_project_name)
            .join(&mrs_platform_version)
            .join(&msvs_runtime)
            .join(&msvs_arch)
            .join(&msvs_configuration);
        mrs_room_library_path_segment = PathBuf::from("mrs/library/mrs_room")
            .join(&mrs_platform_type)
            .join(&mrs_deps_project_name)
            .join(&mrs_platform_version)
            .join(&msvs_runtime)
            .join(&msvs_arch)
            .join(&msvs_configuration);

    } else { // Linux, macOS
        mrs_library_path_segment = PathBuf::from("mrs/library/mrs")
            .join(&mrs_platform_type)
            .join(&mrs_platform_version)
            .join(&mrs_deps_project_name);
        mrs_room_library_path_segment = PathBuf::from("mrs/library/mrs_room")
            .join(&mrs_platform_type)
            .join(&mrs_platform_version)
            .join(&mrs_deps_project_name);
    }
    
    let mrs_library_dir = mrs_base_dir.join(mrs_library_path_segment);
    let mrs_room_library_dir = mrs_base_dir.join(mrs_room_library_path_segment);

    if !mrs_library_dir.is_dir() || !mrs_room_library_dir.is_dir() {
        panic!(
            "MRS precompiled library directories not found. Please check your MRS_PLATFORM_* environment variables and the library structure.\nExpected MRS lib dir: {:?}\nExpected MRS Room lib dir: {:?}",
            mrs_library_dir, mrs_room_library_dir
        );
    }

    // 构建 FFI 库
    // `dst` 是 CMake 构建输出的根目录 (通常在 target/{profile}/build/mrs_ffi-<hash>/)
    let dst = cmake_cfg.build_target("mrs_ffi").build(); //确保 mrs_ffi 是 CMakeLists.txt 中的 target

    // --- 4. 配置链接器 ---
    // 告诉 rustc 在哪里查找 mrs_ffi 静态库
    // CMake 构建的库通常在 dst/build/ (Unix) 或 dst/build/<Config>/ (VS)
    // 对于 cmake crate，库文件通常直接在 dst / {profile} / (如果 CMakeLists.txt 没有指定输出目录)
    // 或者在 dst/lib, dst/build/lib, dst/build 等。
    // cmake crate 文档说明 `dst` 是 CMAKE_BINARY_DIR。
    // 如果我们的 mrs_ffi/CMakeLists.txt 将 libmrs_ffi.a 直接输出到 CMAKE_BINARY_DIR，则 `dst` 就可以了。
    // 假设库在 `dst/build/` (对于单配置生成器如 Makefiles) 或 `dst/build/<PROFILE>/`
    // 更安全的方式是让 cmake crate 找到它。
    println!("cargo:rustc-link-search=native={}", dst.join("build").display()); // 示例路径
    // 如果你的 CMakeLists.txt 设置了 CMAKE_ARCHIVE_OUTPUT_DIRECTORY 到 `${CMAKE_BINARY_DIR}/lib`
    // 则应该是：println!("cargo:rustc-link-search=native={}", dst.join("lib").display());
    // 最简单的情况是 cmake crate 查找的默认位置，通常是 `dst` 本身或其子目录。
    // `cmake` crate 会将 `OUT_DIR/lib` 添加到链接路径，如果库在那里。
    // 也可以直接指定 `dst`，因为 `mrs_ffi` 库的 `CMakeLists.txt` 会把它放到构建目录里。

    println!("cargo:rustc-link-lib=static=mrs_ffi");

    // 告诉 rustc 在哪里查找预编译的 MRS 核心库
    println!("cargo:rustc-link-search=native={}", mrs_library_dir.display());
    println!("cargo:rustc-link-search=native={}", mrs_room_library_dir.display());

    // 链接 MRS 核心库 (根据 mrs_link.cmake 和 mrs_room_link.cmake)
    // 注意：库名称不带 "lib" 前缀和 ".a"/".lib" 后缀
    if mrs_platform_type == "windows" {
        println!("cargo:rustc-link-lib=static=mrs_room_client");
        println!("cargo:rustc-link-lib=static=mrs_room_server");
        println!("cargo:rustc-link-lib=static=mrs");
        println!("cargo:rustc-link-lib=static=enet");
        println!("cargo:rustc-link-lib=static=uv");
        println!("cargo:rustc-link-lib=static=ssl"); // openssl 库名可能是 libssl, ssl
        println!("cargo:rustc-link-lib=static=crypto"); // openssl 库名可能是 libcrypto, crypto
        if mrs_library_dir.join("decrepit.lib").exists() {
            println!("cargo:rustc-link-lib=static=decrepit");
        }
        // Windows 系统库 (来自 mrs_link.cmake)
        println!("cargo:rustc-link-lib=Ws2_32");
        println!("cargo:rustc-link-lib=psapi");
        println!("cargo:rustc-link-lib=Iphlpapi");
        println!("cargo:rustc-link-lib=Userenv");
        println!("cargo:rustc-link-lib=winmm");
        println!("cargo:rustc-link-lib=Advapi32");
        println!("cargo:rustc-link-lib=Gdi32");
        println!("cargo:rustc-link-lib=Crypt32");
    } else { // Linux, macOS
        println!("cargo:rustc-link-lib=static=mrs_room_client");
        println!("cargo:rustc-link-lib=static=mrs_room_server");
        println!("cargo:rustc-link-lib=static=mrs");
        println!("cargo:rustc-link-lib=static=enet");
        println!("cargo:rustc-link-lib=static=uv");
        println!("cargo:rustc-link-lib=static=ssl");
        println!("cargo:rustc-link-lib=static=crypto");
        if mrs_library_dir.join("libdecrepit.a").exists() {
            println!("cargo:rustc-link-lib=static=decrepit");
        }
        // Linux 系统库 (来自 mrs_link.cmake)
        if mrs_platform_type == "linux" {
            println!("cargo:rustc-link-lib=dylib=pthread");
            println!("cargo:rustc-link-lib=dylib=rt");
            println!("cargo:rustc-link-lib=dylib=dl");
        }
        // macOS 通常会自动链接 pthread。
        // C++ 标准库
        println!("cargo:rustc-link-lib=dylib=stdc++"); // 对于 g++/clang
    }


    // --- 5. 使用 bindgen 生成 Rust FFI 绑定 ---
    let bindings = bindgen::Builder::default()
        .header(mrs_ffi_dir.join("include/mrs_ffi.h").to_str().unwrap())
        // 添加 MRS 和 MRS Room 的头文件目录，以便 bindgen 可以解析 mrs_ffi.h 中可能 #include 的 MRS 类型
        .clang_arg(format!("-I{}", mrs_base_dir.join("mrs/include").display()))
        .clang_arg(format!("-I{}", mrs_base_dir.join("mrs_room/include").display()))
        .clang_arg(format!("-I{}", mrs_ffi_dir.join("include").display())) // FFI 库自己的头文件目录
        // 根据 mrs_link.cmake 添加必要的宏定义，例如 -DMRS_LINUX
        // .clang_arg(if mrs_platform_type == "linux" { "-DMRS_LINUX" } else { "" }) // 示例
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new())) // 当头文件改变时，重新运行 build.rs
        .allowlist_function("mrs_.*") // 只生成 mrs_ 开头的函数 (根据你的 FFI 函数命名)
        .allowlist_type("MrsRoom.*Opaque") // 允许特定的不透明类型
        .opaque_type("MrsRoomServerOpaque") // 将这些视为不透明类型
        .opaque_type("MrsRoomClientOpaque")
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("mrs_bindings.rs"))
        .expect("Couldn't write bindings!");

    // --- 6. 告诉 Cargo 何时重新运行 build.rs ---
    println!("cargo:rerun-if-changed={}", mrs_ffi_dir.join("include/mrs_ffi.h").display());
    println!("cargo:rerun-if-changed={}", mrs_ffi_dir.join("src/mrs_ffi.cpp").display());
    println!("cargo:rerun-if-changed={}", mrs_ffi_dir.join("CMakeLists.txt").display());
    // 如果 MRS 核心头文件变化也需要重新构建 (可选，如果它们不经常变)
    // println!("cargo:rerun-if-changed={}", mrs_base_dir.join("mrs/include").display());
    // println!("cargo:rerun-if-changed={}", mrs_base_dir.join("mrs_room/include").display());
}