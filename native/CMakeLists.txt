cmake_minimum_required(VERSION 3.24)
project(PistonMotionNative VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(pistonmotion_core STATIC
    core/Limits.cpp
    core/Segment.cpp
    core/PushTimeline.cpp
)
target_include_directories(pistonmotion_core PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")

if(WIN32)
    add_library(PistonMotion SHARED src/dllmain.cpp)
    target_include_directories(PistonMotion PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}")
    target_link_libraries(PistonMotion PRIVATE pistonmotion_core Version)
    target_compile_definitions(PistonMotion PRIVATE WIN32_LEAN_AND_MEAN NOMINMAX)
    set_target_properties(PistonMotion PROPERTIES
        OUTPUT_NAME "PistonMotion"
        RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/package"
        LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/package"
    )
    foreach(config DEBUG RELEASE RELWITHDEBINFO MINSIZEREL)
        set_target_properties(PistonMotion PROPERTIES
            RUNTIME_OUTPUT_DIRECTORY_${config} "${CMAKE_BINARY_DIR}/package"
            LIBRARY_OUTPUT_DIRECTORY_${config} "${CMAKE_BINARY_DIR}/package"
        )
    endforeach()
endif()

enable_testing()
add_executable(pistonmotion_core_tests tests/core_tests.cpp)
target_link_libraries(pistonmotion_core_tests PRIVATE pistonmotion_core)
add_test(NAME pistonmotion_core_tests COMMAND pistonmotion_core_tests)
