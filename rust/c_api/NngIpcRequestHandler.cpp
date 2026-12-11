#include <nngipc/NngIpcRequestHandler.h>

namespace llt::nngipc {

RequestHandler::RequestHandler(nngipc_request_handle *handle)
    : m_handle(handle)
{
}

RequestHandler::~RequestHandler()
{
    nngipc_request_destroy(m_handle);
}

std::shared_ptr<RequestHandler> RequestHandler::create(const char *name, int timeoutMs)
{
    auto handler = std::shared_ptr<RequestHandler>(new RequestHandler(nullptr));
    handler->m_handle = nngipc_request_create(name, timeoutMs);
    return handler->m_handle ? handler : nullptr;
}

bool RequestHandler::init()
{
    return nngipc_request_init(m_handle);
}

bool RequestHandler::release()
{
    return nngipc_request_release(m_handle);
}

bool RequestHandler::append(const uint8_t *payload, size_t size)
{
    return nngipc_request_append(m_handle, payload, size);
}

bool RequestHandler::send()
{
    return nngipc_request_send(m_handle);
}

bool RequestHandler::recv(uint8_t **payload, size_t *size)
{
    return nngipc_request_recv(m_handle, payload, size);
}

} // namespace llt::nngipc
