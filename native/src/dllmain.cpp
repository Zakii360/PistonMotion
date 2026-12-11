#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <winver.h>

#include <cstddef>
#include <cstdint>
#include <cstdio>

#include "core/Segment.h"

namespace {
void appendLog(const char* message) noexcept {
    wchar_t localAppData[MAX_PATH]{};
    DWORD length = GetEnvironmentVariableW(L"LOCALAPPDATA", localAppData, MAX_PATH);
    if (length == 0 || length >= MAX_PATH) return;

    wchar_t directory[MAX_PATH]{};
    if (_snwprintf_s(directory, MAX_PATH, _TRUNCATE, L"%s\\PistonMotion", localAppData) < 0) return;
    if (!CreateDirectoryW(directory, nullptr) && GetLastError() != ERROR_ALREADY_EXISTS) return;

    wchar_t filePath[MAX_PATH]{};
    if (_snwprintf_s(filePath, MAX_PATH, _TRUNCATE, L"%s\\native.log", directory) < 0) return;
    HANDLE file = CreateFileW(
        filePath,
        FILE_APPEND_DATA,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        nullptr,
        OPEN_ALWAYS,
        FILE_ATTRIBUTE_NORMAL,
        nullptr
    );
    if (file == INVALID_HANDLE_VALUE) return;

    SYSTEMTIME now{};
    GetLocalTime(&now);
    char line[2048]{};
    int written = sprintf_s(
        line,
        sizeof(line),
        "[%04u-%02u-%02u %02u:%02u:%02u] %s\r\n",
        now.wYear,
        now.wMonth,
        now.wDay,
        now.wHour,
        now.wMinute,
        now.wSecond,
        message
    );
    if (written > 0) {
        DWORD bytesWritten{};
        WriteFile(file, line, static_cast<DWORD>(written), &bytesWritten, nullptr);
    }
    CloseHandle(file);
}

void describeGameVersion(char* output, size_t capacity) noexcept {
    output[0] = '\0';
    wchar_t exePath[MAX_PATH]{};
    DWORD pathLength = GetModuleFileNameW(nullptr, exePath, MAX_PATH);
    if (pathLength == 0 || pathLength >= MAX_PATH) {
        sprintf_s(output, capacity, "game executable path unavailable");
        return;
    }

    DWORD ignored{};
    DWORD versionSize = GetFileVersionInfoSizeW(exePath, &ignored);
    if (versionSize == 0) {
        sprintf_s(output, capacity, "game executable version metadata unavailable");
        return;
    }

    auto* versionData = static_cast<BYTE*>(HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, versionSize));
    if (!versionData) {
        sprintf_s(output, capacity, "unable to allocate version metadata buffer");
        return;
    }

    VS_FIXEDFILEINFO* info{};
    UINT infoSize{};
    if (GetFileVersionInfoW(exePath, 0, versionSize, versionData)
        && VerQueryValueW(versionData, L"\\", reinterpret_cast<void**>(&info), &infoSize)
        && info && infoSize >= sizeof(VS_FIXEDFILEINFO)) {
        sprintf_s(
            output,
            capacity,
            "game PE version %u.%u.%u.%u",
            HIWORD(info->dwFileVersionMS),
            LOWORD(info->dwFileVersionMS),
            HIWORD(info->dwFileVersionLS),
            LOWORD(info->dwFileVersionLS)
        );
    } else {
        sprintf_s(output, capacity, "game executable version query failed");
    }

    HeapFree(GetProcessHeap(), 0, versionData);
}

DWORD WINAPI bootstrap(void*) noexcept {
    char gameVersion[256]{};
    describeGameVersion(gameVersion, sizeof(gameVersion));
    appendLog("PistonMotion native bootstrap loaded through the host DLL loader.");
    appendLog(gameVersion);
    appendLog("Renderer adapter is not installed yet; vanilla piston rendering is unchanged.");
    return 0;
}
} // namespace

extern "C" __declspec(dllexport) unsigned int PistonMotionApiVersion() noexcept {
    return 1;
}

extern "C" __declspec(dllexport) float PistonMotionEvaluateSegment(
    long long startTick,
    float from,
    float to,
    double durationTicks,
    double visualTime
) noexcept {
    optipiston::core::Segment segment{};
    segment.startTick = static_cast<int64_t>(startTick);
    segment.from = from;
    segment.to = to;
    segment.length = durationTicks;
    segment.lifetime = durationTicks;
    return optipiston::core::segmentValue(segment, visualTime);
}

BOOL WINAPI DllMain(HINSTANCE instance, DWORD reason, LPVOID) {
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(instance);
        // Do not wait on this thread from DllMain. It runs after the loader lock is released.
        HANDLE thread = CreateThread(nullptr, 0, bootstrap, nullptr, 0, nullptr);
        if (thread) CloseHandle(thread);
    }
    return TRUE;
}
