#include <nngipc/NngIpcResponseHandler.h>

namespace llt::nngipc {

ResponseHandler::ResponseHandler(nngipc_response_handle *handle)
    : m_handle(handle)
{
}

ResponseHandler::~ResponseHandler()
{
    nngipc_response_destroy(m_handle);
}

std::shared_ptr<ResponseHandler> ResponseHandler::create(const char *name, uint32_t workers, OutputCallback callback, void *context)
{
    auto handler = std::shared_ptr<ResponseHandler>(new ResponseHandler(nullptr));
    handler->m_handle = nngipc_response_create(name, workers, callback, context);
    return handler->m_handle ? handler : nullptr;
}

bool ResponseHandler::init()
{
    return nngipc_response_init(m_handle);
}

bool ResponseHandler::release()
{
    return nngipc_response_release(m_handle);
}

bool ResponseHandler::start()
{
    return nngipc_response_start(m_handle);
}

bool ResponseHandler::stop()
{
    return nngipc_response_stop(m_handle);
}

} // namespace llt::nngipc
