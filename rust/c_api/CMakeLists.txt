find_package(Threads REQUIRED)

set(NNGIPC_CONFIG_HEADER "${INCLUDE_OUTPUT_PATH}/nngipc/NngIpcConfig.h")
configure_file(NngIpcConfig.h.in "${NNGIPC_CONFIG_HEADER}" @ONLY)

add_library(nngipc_handler_rust SHARED
    NngIpcResponseHandler.cpp
    NngIpcRequestHandler.cpp
    NngIpcPublishHandler.cpp
    NngIpcSubscribeHandler.cpp
    NngIpcAioWorker.cpp
)
target_compile_features(nngipc_handler_rust PRIVATE cxx_std_17)
# The external NNG library resolves native symbols from the Rust archive.
target_link_libraries(nngipc_handler_rust
    PRIVATE nngipc_c_api_rust Threads::Threads ${CMAKE_DL_LIBS} m
    PUBLIC ${nngipc_rust_nng_target}
)
target_include_directories(nngipc_handler_rust PUBLIC
    "$<BUILD_INTERFACE:${INCLUDE_OUTPUT_PATH}>"
    "$<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>")

install(TARGETS nngipc_handler_rust
    ARCHIVE DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    LIBRARY DESTINATION "${CMAKE_INSTALL_LIBDIR}"
    RUNTIME DESTINATION "${CMAKE_INSTALL_BINDIR}"
    INCLUDES DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}"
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
