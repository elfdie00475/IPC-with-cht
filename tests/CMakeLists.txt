cmake_minimum_required(VERSION 3.13)
project(nngipc_worker_tests LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(NNG_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../prebuild" CACHE PATH "NNG SDK root")
find_package(Threads REQUIRED)
add_executable(aio_message_ownership
    aio_message_ownership.cpp ../NngIpcAioWorker.cpp)
target_include_directories(aio_message_ownership PRIVATE
    .. "${NNG_ROOT}/include")
target_link_libraries(aio_message_ownership PRIVATE
    "${NNG_ROOT}/lib/libnng.so" Threads::Threads)
target_link_options(aio_message_ownership PRIVATE "-Wl,--wrap=nng_msg_free")
enable_testing()
add_test(NAME aio_message_ownership COMMAND aio_message_ownership)
set_tests_properties(aio_message_ownership PROPERTIES TIMEOUT 30)
add_executable(aio_forward_shutdown aio_forward_shutdown.cpp ../NngIpcAioWorker.cpp)
target_include_directories(aio_forward_shutdown PRIVATE .. "${NNG_ROOT}/include")
target_link_libraries(aio_forward_shutdown PRIVATE
    "${NNG_ROOT}/lib/libnng.so" Threads::Threads)
add_test(NAME aio_forward_shutdown COMMAND aio_forward_shutdown)
set_tests_properties(aio_forward_shutdown PROPERTIES TIMEOUT 30)

set(REQUEST_HANDLER_SOURCE "${CMAKE_CURRENT_SOURCE_DIR}/../NngIpcRequestHandler.cpp" CACHE FILEPATH
    "RequestHandler source; optionally select unpatched negative control")
set(NNG_TEST_DIR "${CMAKE_CURRENT_BINARY_DIR}/ipc" CACHE STRING "Owned request fixture endpoint directory")
add_executable(request_nullable_reply request_nullable_reply.cpp
    "${REQUEST_HANDLER_SOURCE}" ../utils.cpp)
target_include_directories(request_nullable_reply PRIVATE .. "${NNG_ROOT}/include")
target_compile_definitions(request_nullable_reply PRIVATE "NNGIPC_DIR_PATH=\"${NNG_TEST_DIR}/\"")
target_link_libraries(request_nullable_reply PRIVATE "${NNG_ROOT}/lib/libnng.so" Threads::Threads)
target_link_options(request_nullable_reply PRIVATE "-Wl,--wrap=malloc" "-Wl,--wrap=free")
add_test(NAME request_nullable_reply COMMAND request_nullable_reply)
set_tests_properties(request_nullable_reply PROPERTIES TIMEOUT 30)
