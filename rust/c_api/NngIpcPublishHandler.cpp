#include <nngipc/NngIpcPublishHandler.h>

namespace llt::nngipc {

PublishHandler::PublishHandler(nngipc_publish_handle *handle)
    : m_handle(handle)
{
}

PublishHandler::~PublishHandler()
{
    nngipc_publish_destroy(m_handle);
}

std::shared_ptr<PublishHandler> PublishHandler::create(const char *name, bool asynchronous)
{
    auto handler = std::shared_ptr<PublishHandler>(new PublishHandler(nullptr));
    handler->m_handle = nngipc_publish_create(name, asynchronous);
    return handler->m_handle ? handler : nullptr;
}

bool PublishHandler::init()
{
    return nngipc_publish_init(m_handle);
}

bool PublishHandler::release()
{
    return nngipc_publish_release(m_handle);
}

bool PublishHandler::append(const uint8_t *payload, size_t size)
{
    return nngipc_publish_append(m_handle, payload, size);
}

bool PublishHandler::send()
{
    return nngipc_publish_send(m_handle);
}

} // namespace llt::nngipc
