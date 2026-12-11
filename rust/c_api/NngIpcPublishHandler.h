#ifndef LLT_NNGIPC_IPCPUBLISHHANDLER_H
#define LLT_NNGIPC_IPCPUBLISHHANDLER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct nngipc_publish_handle nngipc_publish_handle;

nngipc_publish_handle *nngipc_publish_create(const char *name, bool asynchronous);
bool nngipc_publish_init(nngipc_publish_handle *handle);
bool nngipc_publish_append(nngipc_publish_handle *handle, const uint8_t *data, size_t size);
bool nngipc_publish_send(nngipc_publish_handle *handle);
bool nngipc_publish_release(nngipc_publish_handle *handle);
void nngipc_publish_destroy(nngipc_publish_handle *handle);

#ifdef __cplusplus
}

#include <memory>
#include <mutex>
#include <string>
#include <vector>
#include <nng/nng.h>

namespace llt {
namespace nngipc {

class PublishHandler
{
public:
    // Dial asynchronously when the receiving endpoint can start later.
    static std::shared_ptr<PublishHandler> create(const char *ipc_name, bool asynchronousDial = false);

public:
    ~PublishHandler();

    bool init(void);

    bool release(void);

    bool append(const uint8_t *payload, size_t payload_len);

    bool send(void);

private:
    PublishHandler(const PublishHandler &) = delete;
    PublishHandler &operator=(const PublishHandler &) = delete;
    explicit PublishHandler(nngipc_publish_handle *handle);
    nngipc_publish_handle *m_handle = nullptr;

}; // class PublishHandler

} // namespace nngipc
} // namespace llt

#endif // __cplusplus

#endif /* LLT_NNGIPC_IPCPUBLISHHANDLER_H */
