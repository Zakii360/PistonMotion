cmake_minimum_required(VERSION 3.24)
project(PistonMotionCoreTests LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
add_library(pistonmotion_core STATIC
    core/Limits.cpp
    core/Segment.cpp
    core/PushTimeline.cpp
)
target_include_directories(pistonmotion_core PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")
enable_testing()
add_executable(pistonmotion_core_tests tests/core_tests.cpp)
target_link_libraries(pistonmotion_core_tests PRIVATE pistonmotion_core)
add_test(NAME pistonmotion_core_tests COMMAND pistonmotion_core_tests)
