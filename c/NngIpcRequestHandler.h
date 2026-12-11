#ifndef LLT_NNGIPC_IPCREQUESTHANDLER_H
#define LLT_NNGIPC_IPCREQUESTHANDLER_H

#include <memory>
#include <condition_variable>
#include <mutex>
#include <string>
#include <vector>

#include <nng/nng.h>
#include <nng/protocol/reqrep0/req.h>

namespace llt {
namespace nngipc {

class RequestHandler
{
public:
    // Positive timeout bounds initial pipe negotiation and each send/recv.
    // Nonpositive/omitted timeout keeps synchronous dial and default I/O waits.
    static std::shared_ptr<RequestHandler> create(const char *ipc_name,
                                                  int timeout_ms = -1);

public:
    ~RequestHandler();

    bool init(void);

    bool release(void);

    bool append(const uint8_t *payload, size_t payload_len);

    bool send(void);

    // Outputs are optional. Returned nonempty payload is malloc-owned by the
    // caller; a discarded payload is consumed without allocating a copy.
    bool recv(uint8_t **payload, size_t *payload_len);

private:
    RequestHandler(const char *ipc_name, int timeout_ms);
    static void s_dialReady(nng_pipe, nng_pipe_ev, void *context);

private:
    std::mutex m_mutex;
    std::mutex m_dialMutex;
    std::condition_variable m_dialCv;
    bool m_dialConnected = false;

    const std::string m_ipcName;
    const int m_timeoutMs;
    nng_socket m_sock;
    nng_msg *m_msg;
    bool m_init;

}; // class RequestHandler

} // namespace nngipc
} // namespace llt

#endif /* LLT_NNGIPC_IPCREQUESTHANDLER_H */
