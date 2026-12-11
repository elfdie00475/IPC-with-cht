#include <nngipc/NngIpcSubscribeHandler.h>

namespace llt::nngipc {

SubscribeHandler::SubscribeHandler(nngipc_subscribe_handle *handle)
    : m_handle(handle)
{
}

SubscribeHandler::~SubscribeHandler()
{
    nngipc_subscribe_destroy(m_handle);
}

std::shared_ptr<SubscribeHandler> SubscribeHandler::create(const char *name, uint32_t, OutputCallback callback, void *context)
{
    auto handler = std::shared_ptr<SubscribeHandler>(new SubscribeHandler(nullptr));
    handler->m_handle = nngipc_subscribe_create(name, callback, context);
    return handler->m_handle ? handler : nullptr;
}

bool SubscribeHandler::init()
{
    return nngipc_subscribe_init(m_handle);
}

bool SubscribeHandler::release()
{
    return nngipc_subscribe_release(m_handle);
}

bool SubscribeHandler::start()
{
    return start(false);
}

bool SubscribeHandler::start(bool asynchronous)
{
    return nngipc_subscribe_start(m_handle, asynchronous);
}

bool SubscribeHandler::stop()
{
    return nngipc_subscribe_stop(m_handle);
}

bool SubscribeHandler::subscribe(const std::string &prefix)
{
    return nngipc_subscribe_filter(m_handle, reinterpret_cast<const uint8_t *>(prefix.data()), prefix.size(), true);
}

bool SubscribeHandler::unsubscribe(const std::string &prefix)
{
    return nngipc_subscribe_filter(m_handle, reinterpret_cast<const uint8_t *>(prefix.data()), prefix.size(), false);
}

} // namespace llt::nngipc
