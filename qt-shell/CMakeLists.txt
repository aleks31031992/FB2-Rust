cmake_minimum_required(VERSION 3.21)
project(fb2_rust_qt_shell LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
find_package(Qt6 REQUIRED COMPONENTS Widgets)
add_executable(fb2-rust-qt main.cpp)
target_link_libraries(fb2-rust-qt PRIVATE Qt6::Widgets
    "${CMAKE_CURRENT_LIST_DIR}/../target/x86_64-pc-windows-msvc/release/fb2_rust.lib"
    bcrypt userenv ws2_32 advapi32 ntdll shell32 ole32 kernel32 opengl32 synchronization)
if (MSVC)
    target_compile_options(fb2-rust-qt PRIVATE /utf-8)
endif()
set_target_properties(fb2-rust-qt PROPERTIES WIN32_EXECUTABLE TRUE)
