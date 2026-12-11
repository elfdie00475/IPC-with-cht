cmake_minimum_required(VERSION 3.15)
project(NNG-IPC)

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
option(BUILD_EXAMPLES "build examples from NNG" OFF)
option(BUILD_TESTS "build tests" OFF)
set(nngipc_build_with_nng_default ON)
if(NNGIPC_NNG_ROOT)
    set(nngipc_build_with_nng_default OFF)
endif()
option(BUILD_WITH_NNG "Build and package NNG from third_party/nng" "${nngipc_build_with_nng_default}")

if (INCLUDE_OUTPUT_PATH)
else ()
set(INCLUDE_OUTPUT_PATH ${CMAKE_BINARY_DIR}/include CACHE PATH "for install install file path")
endif ()

set(NNGIPC_CONFIG_HEADER "${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcConfig.h")
configure_file(NngIpcConfig.h.in "${NNGIPC_CONFIG_HEADER}" @ONLY)
include_directories(${INCLUDE_OUTPUT_PATH})

if (BUILD_WITH_NNG)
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
    if(NOT NNGIPC_NNG_ROOT OR
       NOT EXISTS "${NNGIPC_NNG_ROOT}/include/nng/nng.h" OR
       NOT EXISTS "${NNGIPC_NNG_ROOT}/lib/libnng.so")
        message(FATAL_ERROR
            "BUILD_WITH_NNG=OFF requires NNGIPC_NNG_ROOT with include/nng/nng.h and lib/libnng.so")
    endif()
    add_library(nng SHARED IMPORTED GLOBAL)
    set_target_properties(nng PROPERTIES
        IMPORTED_LOCATION "${NNGIPC_NNG_ROOT}/lib/libnng.so"
        INTERFACE_INCLUDE_DIRECTORIES "${NNGIPC_NNG_ROOT}/include")
endif() # BUILD_WITH_NNG

add_library(nngipc_handler SHARED
    NngIpcResponseHandler.cpp
    NngIpcRequestHandler.cpp
    NngIpcPublishHandler.cpp
    NngIpcSubscribeHandler.cpp
    NngIpcAioWorker.cpp
    utils.cpp
)
target_link_libraries(nngipc_handler PUBLIC nng)
target_compile_definitions(nngipc_handler PRIVATE "NNGIPC_DIR_PATH=\"${NNGIPC_DIR_PATH}\"")
target_include_directories(nngipc_handler PUBLIC
    "${CMAKE_CURRENT_SOURCE_DIR}"
    "${INCLUDE_OUTPUT_PATH}")

install(TARGETS nngipc_handler
    ARCHIVE DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    LIBRARY DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    RUNTIME DESTINATION "${CMAKE_INSTALL_BINDIR}"
    INCLUDES DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}"
)

if (BUILD_EXAMPLES)
add_subdirectory("demo/pubsub_forwarder")
endif ()

if (BUILD_TESTS)
endif ()

# forwarding tool
add_executable(nngipc_pubsub_forwarder NngIpcPubsubForwarder.c)
target_link_libraries(nngipc_pubsub_forwarder PRIVATE nngipc_handler)

if(CMAKE_SYSTEM_NAME STREQUAL "Linux")
    file(RELATIVE_PATH ipc_install_lib_from_bin
        "${CMAKE_INSTALL_FULL_BINDIR}" "${CMAKE_INSTALL_FULL_LIBDIR}")
    set_target_properties(nngipc_pubsub_forwarder PROPERTIES
        INSTALL_RPATH "$ORIGIN/${ipc_install_lib_from_bin}")
    if(BUILD_WITH_NNG)
        set_target_properties(nngipc_handler PROPERTIES INSTALL_RPATH "$ORIGIN")
    endif()
    if(BUILD_WITH_NNG AND BUILD_EXAMPLES)
        set_target_properties(pubsub_forwarder PROPERTIES
            INSTALL_RPATH "$ORIGIN/${ipc_install_lib_from_bin}")
    endif()
endif() # Linux

install(TARGETS nngipc_pubsub_forwarder
    RUNTIME DESTINATION "${CMAKE_INSTALL_BINDIR}"
)

set(OUTPUT_COLLECTION_HEADER
    ${CMAKE_CURRENT_SOURCE_DIR}/nngipc.h
)
set(OUTPUT_HEADER
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcAioWorker.h
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcPath.h
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcPublishHandler.h
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcRequestHandler.h
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcResponseHandler.h
    ${CMAKE_CURRENT_SOURCE_DIR}/NngIpcSubscribeHandler.h

    ${NNGIPC_CONFIG_HEADER}
)

install(FILES ${OUTPUT_COLLECTION_HEADER} DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}")
install(FILES ${OUTPUT_HEADER} DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}/nngipc")

if (INCLUDE_OUTPUT_PATH)
file(MAKE_DIRECTORY "${INCLUDE_OUTPUT_PATH}")
file(MAKE_DIRECTORY "${INCLUDE_OUTPUT_PATH}/nngipc")
configure_file(nngipc.h ${INCLUDE_OUTPUT_PATH}/nngipc.h COPYONLY)
configure_file(NngIpcAioWorker.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcAioWorker.h COPYONLY)
configure_file(NngIpcPath.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcPath.h COPYONLY)
configure_file(NngIpcPublishHandler.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcPublishHandler.h COPYONLY)
configure_file(NngIpcRequestHandler.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcRequestHandler.h COPYONLY)
configure_file(NngIpcResponseHandler.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcResponseHandler.h COPYONLY)
configure_file(NngIpcSubscribeHandler.h ${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcSubscribeHandler.h COPYONLY)
endif ()
