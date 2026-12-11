#ifndef LLT_NNGIPC_IPCRESPONSEHANDLER_H
#define LLT_NNGIPC_IPCRESPONSEHANDLER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <nngipc/NngIpcAioWorker.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct nngipc_response_handle nngipc_response_handle;

nngipc_response_handle *nngipc_response_create(const char *name, uint32_t workers, nngipc_output_callback callback, void *context);
bool nngipc_response_init(nngipc_response_handle *handle);
bool nngipc_response_start(nngipc_response_handle *handle);
bool nngipc_response_stop(nngipc_response_handle *handle);
bool nngipc_response_release(nngipc_response_handle *handle);
void nngipc_response_destroy(nngipc_response_handle *handle);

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

class ResponseHandler
{
public:
    static std::shared_ptr<ResponseHandler> create(
        const char *ipc_name, uint32_t worker_num = 1,
        OutputCallback cb = nullptr, void *cb_param = nullptr);

public:
    ~ResponseHandler();

    bool init(void);

    bool start(void);

    bool stop(void);

    bool release(void);

private:
    ResponseHandler(const ResponseHandler &) = delete;
    ResponseHandler &operator=(const ResponseHandler &) = delete;
    explicit ResponseHandler(nngipc_response_handle *handle);
    nngipc_response_handle *m_handle = nullptr;

}; // class ResponseHandler

} // namespace nngipc
} // namespace llt

#endif // __cplusplus

#endif /* LLT_NNGIPC_IPCRESPONSEHANDLER_H */
