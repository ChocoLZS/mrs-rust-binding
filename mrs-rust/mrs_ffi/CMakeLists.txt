# my_rust_mrs_app/mrs_ffi/CMakeLists.txt
cmake_minimum_required(VERSION 3.15)
project(mrs_ffi CXX)

# --- 确定 MRS目录 ---
# MRS_DIR_CMAKE 将由 build.rs 通过 -D 参数传入
if(NOT DEFINED MRS_DIR_CMAKE OR NOT EXISTS "${MRS_DIR_CMAKE}")
    message(FATAL_ERROR "MRS_DIR_CMAKE is not defined or does not exist. It should be passed by the Rust build script.")
endif()
set(MRS_BASE_DIR "${MRS_DIR_CMAKE}")
message(STATUS "FFI CMake: Using MRS_BASE_DIR: ${MRS_BASE_DIR}")

# --- 设置 MRS 构建所需的变量 ---
# 这些变量也应该由 build.rs 通过 -D 参数传入，或者从环境变量读取
# MRS_PLATFORM_TYPE, MRS_PLATFORM_VERSION, MRS_DEPS_PROJECT_NAME
# Windows 特有: MRS_MSVS_RUNTIME, MRS_MSVS_ARCH, MRS_MSVS_CONFIGURATION

if(NOT DEFINED MRS_PLATFORM_TYPE)
    message(FATAL_ERROR "MRS_PLATFORM_TYPE must be defined (e.g., via -DMRS_PLATFORM_TYPE=...)")
endif()
if(NOT DEFINED MRS_PLATFORM_VERSION)
    message(FATAL_ERROR "MRS_PLATFORM_VERSION must be defined (e.g., via -DMRS_PLATFORM_VERSION=...)")
endif()
if(NOT DEFINED MRS_DEPS_PROJECT_NAME)
    set(MRS_DEPS_PROJECT_NAME "enet_uv_openssl_1.1.1") # 与 cmake.sh 中类似的默认值
    message(STATUS "FFI CMake: Defaulting MRS_DEPS_PROJECT_NAME to ${MRS_DEPS_PROJECT_NAME}")
endif()

# 设置 MRS 头文件和库目录的基础路径
set(MRS_INCLUDE_DIR       "${MRS_BASE_DIR}/mrs/include")
set(MRS_ROOM_INCLUDE_DIR  "${MRS_BASE_DIR}/mrs_room/include")

# 根据平台类型构造库路径
if(MRS_PLATFORM_TYPE STREQUAL "windows")
    if (NOT DEFINED MRS_MSVS_RUNTIME OR NOT DEFINED MRS_MSVS_ARCH OR NOT DEFINED MRS_MSVS_CONFIGURATION)
        message(FATAL_ERROR "For Windows, MRS_MSVS_RUNTIME, MRS_MSVS_ARCH, and MRS_MSVS_CONFIGURATION must be defined for FFI CMake.")
    endif()
    set(MRS_LIBRARY_SUBPATH "mrs/library/mrs/${MRS_PLATFORM_TYPE}/${MRS_DEPS_PROJECT_NAME}/${MRS_PLATFORM_VERSION}/${MRS_MSVS_RUNTIME}/${MRS_MSVS_ARCH}/${MRS_MSVS_CONFIGURATION}")
    set(MRS_ROOM_LIBRARY_SUBPATH "mrs/library/mrs_room/${MRS_PLATFORM_TYPE}/${MRS_DEPS_PROJECT_NAME}/${MRS_PLATFORM_VERSION}/${MRS_MSVS_RUNTIME}/${MRS_MSVS_ARCH}/${MRS_MSVS_CONFIGURATION}")
else()
    set(MRS_LIBRARY_SUBPATH "mrs/library/mrs/${MRS_PLATFORM_TYPE}/${MRS_PLATFORM_VERSION}/${MRS_DEPS_PROJECT_NAME}")
    set(MRS_ROOM_LIBRARY_SUBPATH "mrs/library/mrs_room/${MRS_PLATFORM_TYPE}/${MRS_PLATFORM_VERSION}/${MRS_DEPS_PROJECT_NAME}")
endif()

set(MRS_LIBRARY_DIR           "${MRS_BASE_DIR}/${MRS_LIBRARY_SUBPATH}")
set(MRS_ROOM_LIBRARY_DIR      "${MRS_BASE_DIR}/${MRS_ROOM_LIBRARY_SUBPATH}")

message(STATUS "FFI CMake: MRS_INCLUDE_DIR: ${MRS_INCLUDE_DIR}")
message(STATUS "FFI CMake: MRS_LIBRARY_DIR: ${MRS_LIBRARY_DIR}")
message(STATUS "FFI CMake: MRS_ROOM_INCLUDE_DIR: ${MRS_ROOM_INCLUDE_DIR}")
message(STATUS "FFI CMake: MRS_ROOM_LIBRARY_DIR: ${MRS_ROOM_LIBRARY_DIR}")

if(NOT EXISTS "${MRS_INCLUDE_DIR}" OR NOT EXISTS "${MRS_ROOM_INCLUDE_DIR}" OR NOT EXISTS "${MRS_LIBRARY_DIR}" OR NOT EXISTS "${MRS_ROOM_LIBRARY_DIR}")
    message(FATAL_ERROR "One or more MRS include/library directories not found. Check paths and variables.\nMRS_INCLUDE_DIR: ${MRS_INCLUDE_DIR}\nMRS_ROOM_INCLUDE_DIR: ${MRS_ROOM_INCLUDE_DIR}\nMRS_LIBRARY_DIR: ${MRS_LIBRARY_DIR}\nMRS_ROOM_LIBRARY_DIR: ${MRS_ROOM_LIBRARY_DIR}")
endif()


# --- 包含 MRS 的链接逻辑 ---
# 为了能正确 include mrs_room_link.cmake 和 mrs_link.cmake，
# 我们需要模拟 CMAKE_CURRENT_LIST_DIR 的期望值。
# mrs_room_link.cmake 期望 CMAKE_CURRENT_LIST_DIR 是 mrs_room 目录
# mrs_link.cmake 期望 CMAKE_CURRENT_LIST_DIR 是 mrs 目录

set(ORIGINAL_CMAKE_CURRENT_LIST_DIR ${CMAKE_CURRENT_LIST_DIR})

# 设置 MSVS_VERSION 以便 windows.cmake 能正确工作 (如果需要)
if(MRS_PLATFORM_TYPE STREQUAL "windows")
    set(MSVS_VERSION ${MRS_PLATFORM_VERSION}) # e.g., 2017, 2019 (matches MRS_PLATFORM_VERSION for windows)
    set(MSVS_RUNTIME ${MRS_MSVS_RUNTIME})
endif()

# 首先包含 mrs_link.cmake (mrs_room_link.cmake 会包含它)
set(CMAKE_CURRENT_LIST_DIR "${MRS_BASE_DIR}/mrs")
# include("${MRS_BASE_DIR}/mrs/mrs_link.cmake") # mrs_room_link.cmake 会做这个

# 然后包含 mrs_room_link.cmake
set(CMAKE_CURRENT_LIST_DIR "${MRS_BASE_DIR}/mrs_room")
include("${MRS_BASE_DIR}/mrs_room/mrs_room_link.cmake")

set(CMAKE_CURRENT_LIST_DIR ${ORIGINAL_CMAKE_CURRENT_LIST_DIR}) # 恢复

# --- 构建 FFI 静态库 ---
add_library(mrs_ffi STATIC
    src/mrs_ffi.cpp
)

target_include_directories(mrs_ffi PUBLIC
    # FFI 库自身的头文件
    $<BUILD_INTERFACE:${CMAKE_CURRENT_LIST_DIR}/include>
    $<INSTALL_INTERFACE:include>
    # MRS 和 MRS_ROOM 的头文件 (通过 include_directories(${MRS_INCLUDE_DIR}) 等已设置)
    ${MRS_INCLUDE_DIR}
    ${MRS_ROOM_INCLUDE_DIR}
)

# FFI 库需要链接到 MRS Room Client 和 Server 的库，以及基础 MRS 库
# MRS_ROOM_CLIENT_LINK_LIBRARIES 和 MRS_ROOM_SERVER_LINK_LIBRARIES
# 已经在 mrs_room_link.cmake 中定义好了。
# 我们需要将我们的 FFI 库链接到这两者（或其合集）。
# MRS_LINK_LIBRARIES 已经包含在上述两个变量中了。

target_link_libraries(mrs_ffi PUBLIC
    ${MRS_ROOM_CLIENT_LINK_LIBRARIES}  # 包含客户端特定库和通用 MRS 库
    # ${MRS_ROOM_SERVER_LINK_LIBRARIES} # 如果服务器库与客户端库有显著区别且未被CLIENT_LINK包含，则添加
    # 通常，一个就够了，或者需要分别添加 LIBMRS_ROOM_SERVER
)

# 确保服务器特定的库也被链接 (LIBMRS_ROOM_SERVER)
# mrs_room_link.cmake 定义了 LIBMRS_ROOM_SERVER
if(TARGET ${LIBMRS_ROOM_SERVER}) # 如果它是一个 IMPORTED target
    target_link_libraries(mrs_ffi PUBLIC ${LIBMRS_ROOM_SERVER})
else() # 否则，假设它是一个库文件名
    target_link_libraries(mrs_ffi PUBLIC "${LIBMRS_ROOM_SERVER}")
endif()


# 设置 C++ 标准 (根据 MRS 项目的需要调整)
set(CMAKE_CXX_STANDARD 11) # 或 14, 17
set(CMAKE_CXX_STANDARD_REQUIRED True)
set(CMAKE_CXX_EXTENSIONS OFF) # 通常是个好主意

# 如果 MRS_PLATFORM_TYPE 是 "windows"，确保 windows.cmake 的设置被应用
if(MRS_PLATFORM_TYPE MATCHES "windows")
    # CMAKE_CXX_FLAGS 可能已经被 mrs_link.cmake 中的 windows.cmake 修改
    # 可以再次应用，或确保 mrs_link.cmake 的包含是有效的
    # set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} /EHsc") (已在mrs_link.cmake中)
endif()

# 对于非 Windows 平台，mrs_link.cmake 添加了 -g -Wall -fPIC
# 这些应该会通过链接传递给 mrs_ffi
if(NOT MRS_PLATFORM_TYPE MATCHES "windows")
    set(CMAKE_CXX_FLAGS "${CMAKE_CXX_FLAGS} -g -Wall -fPIC")
endif()

# 设置输出目录，以便 build.rs 可以找到库文件
# Cargo 的 cmake crate 会处理输出目录，我们通常不需要在这里显式设置
# CMAKE_ARCHIVE_OUTPUT_DIRECTORY, CMAKE_LIBRARY_OUTPUT_DIRECTORY