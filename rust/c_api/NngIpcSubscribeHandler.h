#ifndef LLT_NNGIPC_IPCSUBSCRIBEHANDLER_H
#define LLT_NNGIPC_IPCSUBSCRIBEHANDLER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <nngipc/NngIpcAioWorker.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct nngipc_subscribe_handle nngipc_subscribe_handle;

nngipc_subscribe_handle *nngipc_subscribe_create(const char *name, nngipc_output_callback callback, void *context);
bool nngipc_subscribe_init(nngipc_subscribe_handle *handle);
bool nngipc_subscribe_start(nngipc_subscribe_handle *handle, bool asynchronous);
bool nngipc_subscribe_stop(nngipc_subscribe_handle *handle);
bool nngipc_subscribe_filter(nngipc_subscribe_handle *handle, const uint8_t *prefix, size_t size, bool subscribe);
bool nngipc_subscribe_release(nngipc_subscribe_handle *handle);
void nngipc_subscribe_destroy(nngipc_subscribe_handle *handle);

#ifdef __cplusplus
}

#include <memory>
#include <mutex>
#include <string>
#include <vector>
#include <nng/nng.h>
#include "NngIpcAioWorker.h"

namespace llt {
namespace nngipc {

class SubscribeHandler
{
public:
    static std::shared_ptr<SubscribeHandler> create(
        const char *ipc_name, uint32_t worker_num = 1,
        OutputCallback cb = nullptr, void *cb_param = nullptr);

public:
    ~SubscribeHandler();

    bool init(void);

    bool start(void);
    // Optional producers may start later; retain the original start() symbol.
    bool start(bool asynchronousDial);

    bool stop(void);

    bool release(void);

    bool subscribe(const std::string& subscribe_str);

    bool unsubscribe(const std::string& subscribe_str);

private:
    SubscribeHandler(const SubscribeHandler &) = delete;
    SubscribeHandler &operator=(const SubscribeHandler &) = delete;
    explicit SubscribeHandler(nngipc_subscribe_handle *handle);
    nngipc_subscribe_handle *m_handle = nullptr;

}; // class SubscribeHandler

} // namespace nngipc
} // namespace llt

#endif // __cplusplus

#endif /* LLT_NNGIPC_IPCSUBSCRIBEHANDLER_H */
