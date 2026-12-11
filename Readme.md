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

## 下載

NNG 由 `third_party/nng` Git submodule 提供，固定在上游 `v1.11`（1.11.0）。
第一次下載時，連同 submodule 一起 clone。

```sh
git clone --recurse-submodules https://github.com/elfdie00475/IPC-with-cht.git
cd IPC-with-cht
```

如果已經 clone，在 VS Code 開啟 `IPC-with-cht` 資料夾，從
**Terminal → New Terminal** 開啟終端機，再執行下列命令。

```sh
git submodule update --init --recursive
git submodule status
```

Git 會依目前 checkout 的主 repo commit，下載並切到它鎖定的 submodule 版本。

## 建置與安裝

CMake 需 3.15 以上。請在 `IPC-with-cht` 根目錄執行下列指令。兩種模式都會建置 `nngipc_handler` 和 `nngipc_pubsub_forwarder`。

| `BUILD_WITH_NNG` | NNG 來源 | 安裝內容 |
| --- | --- | --- |
| `ON` | 編譯 `third_party/nng` | ipchandler 的執行檔、標頭和共享庫，以及 NNG 的標頭和共享庫 |
| `OFF` | 使用 `NNGIPC_NNG_ROOT` 指定的 NNG | ipchandler 的執行檔、標頭和共享庫 |

首次設定時，指定 `NNGIPC_NNG_ROOT` 會讓 `BUILD_WITH_NNG` 預設為 `OFF`，其餘情況預設為 `ON`。明確傳入的 `BUILD_WITH_NNG` 值優先。

### 使用 submodule 的 NNG（`ON`）

```sh
cmake -S . -B ./build/ipchandler-host -DCMAKE_BUILD_TYPE=Release -DBUILD_WITH_NNG=ON
cmake --build ./build/ipchandler-host --parallel
cmake --install ./build/ipchandler-host
```

建置產物放在 `build/ipchandler-host/`，NNG 的建置產物位於其中的 `third_party/nng/`。
預設安裝到 `target/`，包含 forwarder、`nngipc.h`、NNG 與 ipchandler 的標頭，以及 `libnngipc_handler.so` 和 `libnng.so`。安裝後可啟動 Proxy。

```sh
./target/bin/nngipc_pubsub_forwarder pubsub_proxy_front.sock pubsub_proxy_back.sock
```

### 使用已安裝的 NNG（`OFF`）

將 `/path/to/nng` 換成外部 NNG 的安裝目錄。該目錄須包含 `include/nng/nng.h` 和符合目標架構的 `lib/libnng.so`。這個模式支援尚未初始化 submodule 的 checkout。

```sh
cmake -S . -B ./build/ipchandler-external -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_WITH_NNG=OFF -DNNGIPC_NNG_ROOT=/path/to/nng \
    -DCMAKE_INSTALL_PREFIX="$PWD/build/ipchandler-external/target"
cmake --build ./build/ipchandler-external --parallel
cmake --install ./build/ipchandler-external
```

使用 `-DCMAKE_INSTALL_PREFIX=<目錄>` 可自訂安裝位置。
