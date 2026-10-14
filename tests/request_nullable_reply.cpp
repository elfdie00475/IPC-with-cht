#include "NngIpcRequestHandler.h"
#include <nng/protocol/reqrep0/rep.h>

#include <array>
#include <atomic>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <thread>

static std::atomic<unsigned> s_allocated{0};
static std::atomic<unsigned> s_freed{0};
static constexpr size_t s_replySize = 16;

extern "C" void *__real_malloc(size_t size);
extern "C" void __real_free(void *pointer);
extern "C" void *__wrap_malloc(size_t size)
{
    void *pointer = __real_malloc(size);
    if (pointer && size == s_replySize) ++s_allocated;
    return pointer;
}
extern "C" void __wrap_free(void *pointer)
{
    if (pointer) ++s_freed;
    __real_free(pointer);
}

int main()
{
    std::error_code error;
    std::filesystem::create_directories(NNGIPC_DIR_PATH, error);
    if (error) return 1;
    nng_socket socket = NNG_SOCKET_INITIALIZER;
    if (nng_rep0_open(&socket) != 0) return 1;
    const std::string address = std::string("ipc://") + NNGIPC_DIR_PATH + "q.sock";
    if (nng_socket_set_ms(socket, NNG_OPT_RECVTIMEO, 2000) != 0 ||
        nng_socket_set_ms(socket, NNG_OPT_SENDTIMEO, 2000) != 0 ||
        nng_listen(socket, address.c_str(), nullptr, 0) != 0) {
        std::fprintf(stderr, "request fixture could not listen on %s\n", address.c_str());
        nng_close(socket);
        return 1;
    }
    std::atomic<bool> stopping{false};
    std::atomic<bool> serverOk{true};
    std::array<uint8_t, s_replySize> expected{};
    expected.fill(0x5a);
    std::thread server([&] {
        while (!stopping) {
            nng_msg *request = nullptr;
            const int receive = nng_recvmsg(socket, &request, 0);
            if (receive != 0) {
                if (!stopping) serverOk = false;
                break;
            }
            const bool empty = nng_msg_len(request) == 1 &&
                *static_cast<uint8_t *>(nng_msg_body(request)) != 0;
            nng_msg_free(request);
            nng_msg *reply = nullptr;
            if (nng_msg_alloc(&reply, empty ? 0 : expected.size()) != 0) {
                serverOk = false; break;
            }
            if (!empty) std::memcpy(nng_msg_body(reply), expected.data(), expected.size());
            if (nng_sendmsg(socket, reply, 0) != 0) {
                nng_msg_free(reply);
                if (!stopping) serverOk = false;
                break;
            }
        }
    });
    auto client = llt::nngipc::RequestHandler::create("q.sock", 1000);
    bool passed = client != nullptr;
    unsigned exchanges = 0;
    for (unsigned round = 0; passed && round < 100; ++round) {
        for (unsigned mode = 0; passed && mode < 4; ++mode) {
            for (uint8_t empty = 0; passed && empty < 2; ++empty) {
                uint8_t *bytes = nullptr;
                size_t size = 999;
                const bool exportBytes = mode & 1;
                const bool exportSize = mode & 2;
                passed = client->append(&empty, sizeof(empty)) && client->send() &&
                    client->recv(exportBytes ? &bytes : nullptr, exportSize ? &size : nullptr);
                if (exportSize && size != (empty ? 0 : expected.size())) passed = false;
                if (exportBytes && ((empty && bytes) || (!empty && (!bytes ||
                    std::memcmp(bytes, expected.data(), expected.size()) != 0)))) passed = false;
                std::free(bytes);
                // Direct RequestHandler allocations must always have an owner,
                // including length-only and fully discarded replies.
                if (s_allocated != s_freed) passed = false;
                ++exchanges;
            }
        }
    }
    if (client && (!client->release() || !client->release())) passed = false;
    client.reset();
    stopping = true;
    if (nng_close(socket) != 0) passed = false;
    server.join();
    passed &= serverOk && s_allocated == s_freed;
    nng_fini();
    std::printf("%s exchanges=%u allocated=%u freed=%u nullable/empty replies\n",
                passed ? "PASS" : "FAIL", exchanges, s_allocated.load(), s_freed.load());
    return passed ? 0 : 1;
}
