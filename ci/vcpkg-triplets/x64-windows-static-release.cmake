# Static libraries and static CRT for Windows release builds (matches RUSTFLAGS=-Ctarget-feature=+crt-static).
set(VCPKG_TARGET_ARCHITECTURE x64)
set(VCPKG_CRT_LINKAGE static)
set(VCPKG_LIBRARY_LINKAGE static)
set(VCPKG_BUILD_TYPE release)
