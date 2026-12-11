if(nngipc_external_nng_root)
    get_filename_component(nngipc_external_nng_root "${nngipc_external_nng_root}"
        ABSOLUTE BASE_DIR "${CMAKE_CURRENT_SOURCE_DIR}")
    set(nng_rust_include "${nngipc_external_nng_root}/include")
    set(nng_rust_library "${nngipc_external_nng_root}/lib/libnng.so")
endif()
if(NNGIPC_NNG_RLIB)
    get_filename_component(nngipc_nng_rlib "${NNGIPC_NNG_RLIB}"
        ABSOLUTE BASE_DIR "${CMAKE_CURRENT_SOURCE_DIR}")
    if(NOT EXISTS "${nngipc_nng_rlib}" OR IS_DIRECTORY "${nngipc_nng_rlib}" OR
       NOT nngipc_nng_rlib MATCHES "/lib[^/]+[.]rlib$")
        message(FATAL_ERROR "NNGIPC_NNG_RLIB must identify a Rust lib*.rlib file.")
    endif()
elseif(nngipc_external_nng_root AND EXISTS "${nngipc_external_nng_root}/lib/libnng.rlib")
    set(nngipc_nng_rlib "${nngipc_external_nng_root}/lib/libnng.rlib")
endif()

if(nngipc_nng_rlib)
    if(NNGIPC_NNG_RLIB_DEPS_DIR)
        get_filename_component(nngipc_nng_rlib_deps_dir "${NNGIPC_NNG_RLIB_DEPS_DIR}"
            ABSOLUTE BASE_DIR "${CMAKE_CURRENT_SOURCE_DIR}")
    else()
        get_filename_component(nngipc_nng_rlib_deps_dir "${nngipc_nng_rlib}" DIRECTORY)
    endif()
    if(NOT IS_DIRECTORY "${nngipc_nng_rlib_deps_dir}")
        message(FATAL_ERROR "Rust NNG dependency directory does not exist: ${nngipc_nng_rlib_deps_dir}")
    endif()
endif()

if(NOT nng_rust_include OR NOT EXISTS "${nng_rust_include}/nng/nng.h")
    message(FATAL_ERROR "Set NNGIPC_ROOT or NNGIPC_NNG_ROOT to a prefix containing include/nng/nng.h for the C/C++ interface.")
endif()
file(STRINGS "${nng_rust_include}/nng/nng.h" nng_major REGEX "^#define NNG_MAJOR_VERSION ")
file(STRINGS "${nng_rust_include}/nng/nng.h" nng_minor REGEX "^#define NNG_MINOR_VERSION ")
if(NOT nng_major MATCHES " 2$" OR NOT nng_minor MATCHES " [1-9][0-9]*$")
    message(FATAL_ERROR "The Rust ipchandler requires NNG 2.1 or later in the 2.x series.")
endif()

if(nng_rust_library AND EXISTS "${nng_rust_library}")
    add_library(nng SHARED IMPORTED GLOBAL)
    set_target_properties(nng PROPERTIES
        IMPORTED_LOCATION "${nng_rust_library}"
        INTERFACE_INCLUDE_DIRECTORIES "${nng_rust_include}")
    set(nngipc_rust_nng_target nng)
elseif(NOT nngipc_nng_rlib)
    message(FATAL_ERROR "The external Rust NNG prefix must provide lib/libnng.rlib or lib/libnng.so.")
endif()
