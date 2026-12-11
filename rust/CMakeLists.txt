find_program(CARGO_EXECUTABLE NAMES cargo)
if(NOT CARGO_EXECUTABLE)
    message(FATAL_ERROR "BUILD_RUST requires Cargo. Add it to PATH or set CARGO_EXECUTABLE.")
endif()
set(NNGIPC_RUST_TARGET "" CACHE STRING "Cargo target triple for the Rust build")
if(CMAKE_CROSSCOMPILING AND NOT NNGIPC_RUST_TARGET)
    message(FATAL_ERROR "Set NNGIPC_RUST_TARGET when cross-compiling Rust ipchandler.")
endif()

set(cargo_output "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(cargo_build_dir "${cargo_output}")
if(CMAKE_BUILD_TYPE STREQUAL "Debug")
    set(cargo_profile dev)
    set(cargo_profile_dir debug)
else()
    set(cargo_profile release)
    set(cargo_profile_dir release)
endif()
set(cargo_args --features c-api)
set(cargo_workspace "${CMAKE_CURRENT_SOURCE_DIR}")
set(cargo_lock_option --locked)
set(cargo_env "NNGIPC_DIR_PATH=${NNGIPC_DIR_PATH}" ${nngipc_rust_nng_env})
if(nngipc_nng_rlib)
    include("${CMAKE_CURRENT_LIST_DIR}/../cmake/PrebuiltRustNng.cmake")
endif()

if(NNGIPC_RUST_TARGET)
    list(APPEND cargo_args --target "${NNGIPC_RUST_TARGET}")
    string(APPEND cargo_build_dir "/${NNGIPC_RUST_TARGET}")
    string(REPLACE "-" "_" cargo_target_env "${NNGIPC_RUST_TARGET}")
    string(TOUPPER "${cargo_target_env}" cargo_linker_env)
    foreach(nng_setting IN LISTS nngipc_rust_nng_env)
        list(APPEND cargo_env "${cargo_linker_env}_${nng_setting}")
    endforeach()
    if(CMAKE_CROSSCOMPILING)
        list(APPEND cargo_env
            "CARGO_TARGET_${cargo_linker_env}_LINKER=${CMAKE_C_COMPILER}"
            "CC_${cargo_target_env}=${CMAKE_C_COMPILER}"
            "AR_${cargo_target_env}=${CMAKE_AR}")
    endif()
endif() # NNGIPC_RUST_TARGET

if(nngipc_rust_needs_bindgen)
    # Bindgen uses libclang, which may be installed without a Clang resource directory.
    # Use the same system headers as the selected C compiler, including its cross sysroot.
    set(bindgen_env BINDGEN_EXTRA_CLANG_ARGS)
    set(bindgen_args "$ENV{BINDGEN_EXTRA_CLANG_ARGS}")
    if(NNGIPC_RUST_TARGET)
        set(bindgen_env "BINDGEN_EXTRA_CLANG_ARGS_${cargo_target_env}")
        if(DEFINED ENV{BINDGEN_EXTRA_CLANG_ARGS_${NNGIPC_RUST_TARGET}})
            set(bindgen_env "BINDGEN_EXTRA_CLANG_ARGS_${NNGIPC_RUST_TARGET}")
        endif()
        if(DEFINED ENV{${bindgen_env}})
            set(bindgen_args "$ENV{${bindgen_env}}")
        endif()
    endif()
    foreach(include_dir IN LISTS CMAKE_C_IMPLICIT_INCLUDE_DIRECTORIES)
        string(APPEND bindgen_args " -isystem \"${include_dir}\"")
    endforeach()
    list(APPEND cargo_env "${bindgen_env}=${bindgen_args}")
endif() # External native NNG

set(cargo_ffi_archive "${cargo_build_dir}/${cargo_profile_dir}/${CMAKE_STATIC_LIBRARY_PREFIX}nngipc${CMAKE_STATIC_LIBRARY_SUFFIX}")

add_custom_target(nngipc_rust ALL
    BYPRODUCTS "${cargo_ffi_archive}"
    COMMAND "${CMAKE_COMMAND}" -E env ${cargo_env}
        "${CARGO_EXECUTABLE}" build ${cargo_lock_option} --profile "${cargo_profile}"
        --manifest-path "${cargo_workspace}/Cargo.toml"
        --target-dir "${cargo_output}" ${cargo_args}
    WORKING_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}"
    USES_TERMINAL
    VERBATIM
)

add_library(nngipc_c_api_rust STATIC IMPORTED)
set_target_properties(nngipc_c_api_rust PROPERTIES IMPORTED_LOCATION "${cargo_ffi_archive}")
add_dependencies(nngipc_c_api_rust nngipc_rust)
if(nngipc_nng_rlib AND CMAKE_SYSTEM_NAME STREQUAL "Linux")
    target_link_options(nngipc_c_api_rust INTERFACE "LINKER:-z,defs")
endif()

if(nngipc_rust_install_nng_headers)
    install(DIRECTORY "${nng_rust_include}/nng" DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}")
endif()

install(PROGRAMS "${cargo_build_dir}/${cargo_profile_dir}/nngipc_pubsub_forwarder${CMAKE_EXECUTABLE_SUFFIX}"
    DESTINATION "${CMAKE_INSTALL_BINDIR}")

add_subdirectory(c_api)

if(BUILD_TESTS)
    if(NOT EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/checks/ipc_contract.rs")
        message(FATAL_ERROR "BUILD_TESTS requires the local rust/checks/ipc_contract.rs file.")
    endif()
    add_test(NAME nngipc_rust_contract
        COMMAND "${CMAKE_COMMAND}" -E env ${cargo_env}
            "${CARGO_EXECUTABLE}" test ${cargo_lock_option} --profile "${cargo_profile}"
            --manifest-path "${cargo_workspace}/Cargo.toml" --target-dir "${cargo_output}"
            ${cargo_args} --features contract-tests --test ipc_contract -- --test-threads=1
        WORKING_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}"
    )
endif() # BUILD_TESTS
