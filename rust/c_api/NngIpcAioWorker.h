#ifndef LLT_NNGIPC_IPCAIOWORKER_H
#define LLT_NNGIPC_IPCAIOWORKER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <nng/nng.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct nngipc_aio_handle nngipc_aio_handle;

// Callback input is borrowed during the call. A nonempty reply must be allocated
// with malloc. The worker releases it after use. Keep context valid until stop
// or release returns. Call stop/release/destroy from outside the callback.
typedef void (*nngipc_output_callback)(void *, const uint8_t *, size_t, uint8_t **, size_t *);

enum nngipc_aio_type {
    NNGIPC_AIO_RESPONSE,
    NNGIPC_AIO_SUBSCRIBE,
};

// The caller keeps socket open until the worker is released.
nngipc_aio_handle *nngipc_aio_create(nng_socket socket, int32_t type, nngipc_output_callback callback, void *context);
bool nngipc_aio_init(nngipc_aio_handle *handle);
void nngipc_aio_start(nngipc_aio_handle *handle);
void nngipc_aio_stop(nngipc_aio_handle *handle);
bool nngipc_aio_filter(nngipc_aio_handle *handle, const uint8_t *prefix, size_t size, bool subscribe);
bool nngipc_aio_release(nngipc_aio_handle *handle);
void nngipc_aio_destroy(nngipc_aio_handle *handle);

#ifdef __cplusplus
}

#include <memory>
#include <string>
#include <vector>
#include <atomic>
#include <mutex>
#include <thread>
#include <nng/nng.h>

namespace llt {
namespace nngipc {

using OutputCallback = nngipc_output_callback;

class AioWorker {
public:
    enum STATE { INIT, RECV, SEND, ERROR };
    enum TYPE { Response, Subscribe };

public:
    static std::shared_ptr<AioWorker> create(nng_socket sock, TYPE type,
        OutputCallback cb, void *cb_param);

public:
    ~AioWorker();

    bool init(void);

    void start(void);

    void stop(void);

    bool release(void);

    bool subscribe(const std::string& subscribe_str);

    bool unsubscribe(const std::string& subscribe_str);

private:
    AioWorker(const AioWorker &) = delete;
    AioWorker &operator=(const AioWorker &) = delete;
    explicit AioWorker(nngipc_aio_handle *handle);
    nngipc_aio_handle *m_handle = nullptr;

};

} // namespace nngipc
} // namespace llt

#endif // __cplusplus

#endif /* LLT_NNGIPC_IPCAIOWORKER_H */
