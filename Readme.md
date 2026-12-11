# ipchandler PubSub 動作更新

目前的 `PublishHandler` 與 `SubscribeHandler` 都透過`nngipc_pubsub_forwarder` 傳遞事件。
每組通道使用兩個`IPC 位址`，可讓多個 Publisher 發送事件，由多個 Subscriber 各自接收符合訂閱條件的訊息。

## 為什麼移除直連型 PubSub

舊模式讓 Publisher 和 Subscriber 共用一個 IPC 位址。同一位址只能有一個 PUB (ng_listen)，在多 Process 的情況偏麻煩，因此移除。

### NNG 1.11.0 的 Host 實測
- 條件：三個 PUB (ng_listen) 對三個 SUB (ng_dial)，都是連線同一 IPC 位址。
- 實驗：先開 PUB A 與 SUB A,B,C 發6個 event。之後再開 PUB B, C。
- 結果：PUB A 發送的event是SUB A,B,C 是可以正常收到的。但是 PUB B, C 在 create 時，遇到 `Already in_use` 的 error。

## 啟動 Proxy

```text
PublishHandler (PUB) ──dial──▶ 上行 listener (SUB)
                                      │
                              nng_device 轉送
                                      ▼
SubscribeHandler (SUB) ─dial─▶ 下行 listener (PUB)
```

以 `nngipc_pubsub_forwarder <上行檔名> <下行檔名>` 啟動。兩個參數須是不同的 IPC 位址，例如 `pubsub_proxy_front.sock`，而完整 IPC 位址由程式組合。
目錄預設為 `/tmp/nngipc/`，可用 CMake 的 `-DNNGIPC_DIR_PATH=<目錄>` 設定。

## 下載、建置與安裝

NNG 由 `third_party/nng` Git submodule 提供，固定在上游 `v1.11`（1.11.0）。
第一次下載後，CMake 3.15 以上會用目前的編譯器一併建置 NNG、`nngipc_handler`
及 `nngipc_pubsub_forwarder`。在 Kneron 工作區根目錄執行以下命令。

```sh
git -C code/ipchandler submodule update --init -- third_party/nng
cmake -S code/ipchandler -B code/build/ipchandler-host -DCMAKE_BUILD_TYPE=Release
cmake --build code/build/ipchandler-host --parallel
cmake --install code/build/ipchandler-host
```

中間產物在 `code/build/ipchandler-host/`，NNG 的中間產物在該 build
目錄內的 `third_party/nng/`。獨立建置預設安裝至 `code/ipchandler/target/`。

| 安裝路徑（相對於 `target/`） | 內容 |
| --- | --- |
| `bin/` | `nngipc_pubsub_forwarder` |
| `lib/` | `libnngipc_handler.so` 和 `libnng.so` |
| `include/` | `nngipc.h`、NNG 及 ipchandler public headers |

```sh
./code/ipchandler/target/bin/nngipc_pubsub_forwarder pubsub_proxy_front.sock pubsub_proxy_back.sock
```

可用 `-DCMAKE_INSTALL_PREFIX=<目錄>` 自訂安裝位置。沿用原本的 build
目錄時，建議另開一個新目錄，避免沿用舊 cache 的安裝路徑與依賴設定。
SDK141 聚合建置仍由上層傳入 `NNGIPC_NNG_ROOT`，連結 SDK 的 NNG。
