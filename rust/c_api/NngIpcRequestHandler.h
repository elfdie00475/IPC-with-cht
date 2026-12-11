#ifndef LLT_NNGIPC_IPCREQUESTHANDLER_H
#define LLT_NNGIPC_IPCREQUESTHANDLER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct nngipc_request_handle nngipc_request_handle;

nngipc_request_handle *nngipc_request_create(const char *name, int32_t timeout_ms);
bool nngipc_request_init(nngipc_request_handle *handle);
bool nngipc_request_append(nngipc_request_handle *handle, const uint8_t *data, size_t size);
bool nngipc_request_send(nngipc_request_handle *handle);
// Outputs are optional. Release a returned payload with free().
bool nngipc_request_recv(nngipc_request_handle *handle, uint8_t **data, size_t *size);
bool nngipc_request_release(nngipc_request_handle *handle);
void nngipc_request_destroy(nngipc_request_handle *handle);

#ifdef __cplusplus
}

#include <memory>
#include <condition_variable>
#include <mutex>
#include <string>
#include <vector>
#include <nng/nng.h>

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
    RequestHandler(const RequestHandler &) = delete;
    RequestHandler &operator=(const RequestHandler &) = delete;
    explicit RequestHandler(nngipc_request_handle *handle);
    nngipc_request_handle *m_handle = nullptr;

}; // class RequestHandler

} // namespace nngipc
} // namespace llt

#endif // __cplusplus

#endif /* LLT_NNGIPC_IPCREQUESTHANDLER_H */
