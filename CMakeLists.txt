cmake_minimum_required(VERSION 3.15)
project(ipc_handler)

option(BUILD_C "Build the C/C++ ipchandler" ON)
option(BUILD_RUST "Build the Rust ipchandler" OFF)

if(BUILD_C AND BUILD_RUST)
    message(FATAL_ERROR "BUILD_C and BUILD_RUST are mutually exclusive.")
endif()

project(NNG-IPC LANGUAGES C)
if(BUILD_C OR BUILD_RUST)
    enable_language(CXX)
endif()

if(CMAKE_SOURCE_DIR STREQUAL CMAKE_CURRENT_SOURCE_DIR AND CMAKE_INSTALL_PREFIX_INITIALIZED_TO_DEFAULT)
    set(CMAKE_INSTALL_PREFIX "${CMAKE_CURRENT_SOURCE_DIR}/target" CACHE PATH "Install directory" FORCE)
endif()
include(GNUInstallDirs)

# 設置 C++ 標準
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED True)

set(CMAKE_INCLUDE_CURRENT_DIR ON)
set(CMAKE_INCLUDE_CURRENT_DIR_IN_INTERFACE ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

# custom option
# Keep a single path contract for generated headers and endpoint joins: the
# directory always ends in '/', while endpoint names never start with one.
# Use STRING rather than PATH because CMake normalizes PATH values by stripping
# the trailing '/', which would violate the endpoint-join contract.
set(NNGIPC_DIR_PATH "/tmp/nngipc/" CACHE STRING "set ipc folder path")
string(REGEX REPLACE "/+$" "" NNGIPC_DIR_PATH_BASE "${NNGIPC_DIR_PATH}")
set(NNGIPC_DIR_PATH "${NNGIPC_DIR_PATH_BASE}/" CACHE STRING "set ipc folder path" FORCE)

set(NNGIPC_NNG_ROOT "" CACHE PATH "External NNG installation prefix")
set(NNGIPC_ROOT "" CACHE PATH "Fallback prefix for external NNG")
set(NNGIPC_NNG_RLIB "" CACHE FILEPATH "Prebuilt Rust nng crate")
set(NNGIPC_NNG_RLIB_DEPS_DIR "" CACHE PATH "Directory containing dependencies of the prebuilt nng crate")
set(nngipc_external_nng_root "${NNGIPC_NNG_ROOT}")
if(NOT nngipc_external_nng_root)
    set(nngipc_external_nng_root "${NNGIPC_ROOT}")
endif()
option(BUILD_EXAMPLES "build examples from NNG" OFF)
option(BUILD_TESTS "build tests" OFF)
if(BUILD_TESTS)
    enable_testing()
endif()
set(nngipc_build_with_nng_default ON)
if(nngipc_external_nng_root OR (BUILD_RUST AND NNGIPC_NNG_RLIB))
    set(nngipc_build_with_nng_default OFF)
endif()
option(BUILD_WITH_NNG "Build NNG from third_party" "${nngipc_build_with_nng_default}")

if(NOT INCLUDE_OUTPUT_PATH)
    set(INCLUDE_OUTPUT_PATH "${CMAKE_BINARY_DIR}/include" CACHE PATH "ipchandler header output directory")
endif()

if(NOT BUILD_WITH_NNG AND (BUILD_C OR BUILD_RUST))
    if(NOT nngipc_external_nng_root AND NOT (BUILD_RUST AND NNGIPC_NNG_RLIB))
        message(FATAL_ERROR "BUILD_WITH_NNG=OFF requires NNGIPC_NNG_ROOT, NNGIPC_ROOT or a prebuilt Rust NNG crate.")
    endif()
endif() # External NNG

if (BUILD_C)
    if(BUILD_WITH_NNG)
        if(NOT EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/third_party/nng/CMakeLists.txt")
            message(FATAL_ERROR "NNG submodule is missing. Run git submodule update --init -- third_party/nng in the ipchandler repository.")
        endif()

        set(BUILD_SHARED_LIBS ON)
        set(NNG_TESTS OFF)
        set(NNG_TOOLS OFF)
        set(NNG_ENABLE_NNGCAT OFF)

        # NNG's exported target must be independent of caller link_libraries().
        get_property(ipc_parent_link_libraries DIRECTORY PROPERTY LINK_LIBRARIES)
        set_property(DIRECTORY PROPERTY LINK_LIBRARIES "")
        add_subdirectory(third_party/nng)

        set_property(DIRECTORY PROPERTY LINK_LIBRARIES "${ipc_parent_link_libraries}")
        set_target_properties(nng PROPERTIES INSTALL_RPATH "")
    else ()
        get_filename_component(nngipc_external_nng_root "${nngipc_external_nng_root}"
            ABSOLUTE BASE_DIR "${CMAKE_CURRENT_SOURCE_DIR}")
        set(nngipc_external_nng_include "${nngipc_external_nng_root}/include")
        set(nngipc_external_nng_library "${nngipc_external_nng_root}/lib/libnng.so")
        if(NOT EXISTS "${nngipc_external_nng_include}/nng/nng.h" OR
        NOT EXISTS "${nngipc_external_nng_library}")
            message(FATAL_ERROR
                "External NNG prefix ${nngipc_external_nng_root} must contain include/nng/nng.h and lib/libnng.so.")
        endif()

        if(NOT EXISTS "${nngipc_external_nng_include}/nng/protocol/pubsub0/pub.h")
            message(FATAL_ERROR "The C/C++ ipchandler requires NNG 1.x protocol headers.")
        endif()

        add_library(nng SHARED IMPORTED GLOBAL)
        set_target_properties(nng PROPERTIES
            IMPORTED_LOCATION "${nngipc_external_nng_library}"
            INTERFACE_INCLUDE_DIRECTORIES "${nngipc_external_nng_include}")
    endif() # BUILD_WITH_NNG

    add_subdirectory(c)
elseif (BUILD_RUST)
    if(BUILD_WITH_NNG)
        set(nngipc_rust_nng_env "NNG_STATIC=1" "NNG_NO_VENDOR=0" "NNG_DIR=")
        set(nngipc_rust_install_nng_headers TRUE)
    else()
        include(cmake/ExternalRustNng.cmake)
        if(NOT nngipc_nng_rlib)
            set(nngipc_rust_nng_env "NNG_STATIC=0" "NNG_NO_VENDOR=1" "NNG_DIR=${nngipc_external_nng_root}")
            set(nngipc_rust_needs_bindgen TRUE)
        endif()
    endif()

    if(NOT nngipc_nng_rlib)
        set(nng_rust_source "${CMAKE_CURRENT_SOURCE_DIR}/third_party/nng-rs")
        if(NOT EXISTS "${nng_rust_source}/nng/Cargo.toml" OR
           NOT EXISTS "${nng_rust_source}/nng-sys/Cargo.toml")
            message(FATAL_ERROR "Run git submodule update --init -- third_party/nng-rs.")
        endif()
        if(BUILD_WITH_NNG)
            if(NOT EXISTS "${nng_rust_source}/nng-sys/nng/CMakeLists.txt")
                message(FATAL_ERROR "Run git submodule update --init --recursive -- third_party/nng-rs.")
            endif()
            set(nng_rust_include "${nng_rust_source}/nng-sys/nng/include")
        endif()
    endif()

    if(NOT nngipc_rust_nng_target)
        # For static NNG, the Rust archive supplies the library and this target supplies its headers.
        add_library(nngipc_rust_nng_headers INTERFACE)
        target_include_directories(nngipc_rust_nng_headers INTERFACE "$<BUILD_INTERFACE:${nng_rust_include}>")
        set(nngipc_rust_nng_target nngipc_rust_nng_headers)
    endif()

    add_subdirectory(rust)
endif () # BUILD_C / BUILD_RUST
