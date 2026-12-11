#include <nngipc/NngIpcAioWorker.h>

namespace llt::nngipc {

AioWorker::AioWorker(nngipc_aio_handle *handle)
    : m_handle(handle)
{
}

AioWorker::~AioWorker()
{
    nngipc_aio_destroy(m_handle);
}

std::shared_ptr<AioWorker> AioWorker::create(nng_socket socket, TYPE type, OutputCallback callback, void *context)
{
    auto handler = std::shared_ptr<AioWorker>(new AioWorker(nullptr));
    handler->m_handle = nngipc_aio_create(socket, static_cast<int32_t>(type), callback, context);
    return handler->m_handle ? handler : nullptr;
}

bool AioWorker::init()
{
    return nngipc_aio_init(m_handle);
}

bool AioWorker::release()
{
    return nngipc_aio_release(m_handle);
}

void AioWorker::start()
{
    nngipc_aio_start(m_handle);
}

void AioWorker::stop()
{
    nngipc_aio_stop(m_handle);
}

bool AioWorker::subscribe(const std::string &prefix)
{
    return nngipc_aio_filter(m_handle, reinterpret_cast<const uint8_t *>(prefix.data()), prefix.size(), true);
}

bool AioWorker::unsubscribe(const std::string &prefix)
{
    return nngipc_aio_filter(m_handle, reinterpret_cast<const uint8_t *>(prefix.data()), prefix.size(), false);
}

} // namespace llt::nngipc
