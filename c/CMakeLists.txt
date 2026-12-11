
# 設置 C++ 標準
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED True)

set(CMAKE_INCLUDE_CURRENT_DIR ON)
set(CMAKE_INCLUDE_CURRENT_DIR_IN_INTERFACE ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

set(NNGIPC_CONFIG_HEADER "${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcConfig.h")
configure_file(NngIpcConfig.h.in "${NNGIPC_CONFIG_HEADER}" @ONLY)
include_directories(${INCLUDE_OUTPUT_PATH})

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
