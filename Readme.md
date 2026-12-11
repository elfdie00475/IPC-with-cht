
## 下載

C/C++ 版使用 `third_party/nng` 的 NNG 1.11.0。Rust 版使用
`third_party/nng-rs`，固定在 `7e7ad8b`，其內的 NNG submodule 為 2.1.0。
第一次下載時，可將兩套依賴連同巢狀 submodule 一起 clone。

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

CMake 需 3.15 以上。請在 `IPC-with-cht` 根目錄執行下列指令。未指定外部 NNG 時，
預設建置 C/C++ 版並使用 `third_party/nng`（`BUILD_C=ON`、`BUILD_RUST=OFF`、
`BUILD_WITH_NNG=ON`）。要建置 Rust 版，請設 `BUILD_C=OFF`、`BUILD_RUST=ON`。
兩個選項互斥。`BUILD_TESTS` 預設為 `OFF`。

首次設定時，指定 `NNGIPC_NNG_ROOT` 或 `NNGIPC_ROOT` 會讓 `BUILD_WITH_NNG`
預設為 `OFF`，其餘情況預設為 `ON`。明確傳入的 `BUILD_WITH_NNG` 值優先。
同時指定兩個前綴時，使用 `NNGIPC_NNG_ROOT`。

### C/C++ 版

`BUILD_C=ON` 會從 `c/` 建置 `nngipc_handler` 和 `nngipc_pubsub_forwarder`。

| `BUILD_WITH_NNG` | NNG 來源 | 安裝內容 |
| --- | --- | --- |
| `ON` | 編譯 `third_party/nng` | ipchandler 的執行檔、標頭和共享庫，以及 NNG 的標頭和共享庫 |
| `OFF` | 使用 `NNGIPC_NNG_ROOT` 指定的 NNG | ipchandler 的執行檔、標頭和共享庫 |

#### 使用 submodule 的 NNG（`ON`）

```sh
cmake -S . -B ./build/ipchandler-host -DCMAKE_BUILD_TYPE=Release
cmake --build ./build/ipchandler-host --parallel
cmake --install ./build/ipchandler-host
```

建置產物放在 `build/ipchandler-host/`，NNG 的建置產物位於其中的 `third_party/nng/`。
預設安裝到 `target/`，包含 forwarder、`nngipc.h`、NNG 與 ipchandler 的標頭，以及 `libnngipc_handler.so` 和 `libnng.so`。安裝後可啟動 Proxy。

```sh
./target/bin/nngipc_pubsub_forwarder pubsub_proxy_front.sock pubsub_proxy_back.sock
```

#### 使用已安裝的 NNG（`OFF`）

將 `/path/to/nng` 換成外部 NNG 1.x 的安裝目錄。該目錄須包含 NNG 1.x 標頭及符合
目標架構的 `lib/libnng.so`。這個模式支援尚未初始化 submodule 的 checkout。

```sh
cmake -S . -B ./build/ipchandler-external -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_WITH_NNG=OFF -DNNGIPC_NNG_ROOT=/path/to/nng \
    -DCMAKE_INSTALL_PREFIX="$PWD/build/ipchandler-external/target"
cmake --build ./build/ipchandler-external --parallel
cmake --install ./build/ipchandler-external
```

使用 `-DCMAKE_INSTALL_PREFIX=<目錄>` 可自訂安裝位置。

### Rust 版

`BUILD_RUST=ON` 會一起建置 `rust/` 的 `nngipc` crate、Rust forwarder 和
`rust/c_api` 的 `libnngipc_handler_rust.so`，並安裝 C/C++ 標頭。需要 Rust/Cargo
1.82 以上與 C/C++ 編譯工具鏈。可用 `-DCARGO_EXECUTABLE=<路徑>` 選擇 Cargo。

#### 使用 submodule 的 NNG（`ON`）

`BUILD_WITH_NNG=ON` 時，最外層 CMake 選用 `third_party/nng-rs`。
`rust/CMakeLists.txt` 依照傳入的 NNG 設定執行 Cargo，並管理 Rust 的建置產物和安裝。
Cargo 建置 Rust 依賴並靜態連結其中鎖定的 NNG 2.1.0。

```sh
git submodule update --init --recursive -- third_party/nng-rs
cmake -S . -B ./build/ipchandler-rust -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=ON \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/rust"
cmake --build ./build/ipchandler-rust --parallel
cmake --install ./build/ipchandler-rust
./target/rust/bin/nngipc_pubsub_forwarder pubsub_proxy_front.sock pubsub_proxy_back.sock
```

#### 使用已安裝的原生 NNG（`OFF`）

Cargo 使用 `third_party/nng-rs` 的 Rust 原始碼。外部前綴需包含 NNG 2.1 以上的
2.x 標頭 `include/nng/nng.h` 和目標架構的
`lib/libnng.so`。此模式使用 `libclang` 產生 bindings，並動態連結外部 NNG。
請在執行環境提供這套 NNG 的共享庫。

```sh
git submodule update --init -- third_party/nng-rs
cmake -S . -B ./build/ipchandler-rust-external -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_ROOT=/path/to/nng-2.1 -DCMAKE_INSTALL_PREFIX="$PWD/target/rust-external"
cmake --build ./build/ipchandler-rust-external --parallel
cmake --install ./build/ipchandler-rust-external
```

#### 使用預編譯的 Rust NNG（`OFF`）

外部前綴若有 `lib/libnng.rlib`，最外層 CMake 會把它的路徑傳給 Rust 子目錄。也可用
`NNGIPC_NNG_RLIB` 指定確切的 `.rlib` 檔案。相依的 Rust 產物（例如
`libnng_sys-*.rlib` 和 `liblog-*.rlib`）預設從同一個目錄取得，亦可用
`NNGIPC_NNG_RLIB_DEPS_DIR` 指定目錄。這些產物需來自同一套建置，與呼叫端
使用相同 Rust 編譯器版本及 target，且 `nng` crate 須啟用 `ffi-module`。
此模式可在尚未初始化 `third_party/nng-rs` 的 checkout 建置。

```sh
cmake -S . -B ./build/ipchandler-rust-prebuilt -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_ROOT=/path/to/nng-rust -DCMAKE_INSTALL_PREFIX="$PWD/target/rust-prebuilt"
cmake --build ./build/ipchandler-rust-prebuilt --parallel
cmake --install ./build/ipchandler-rust-prebuilt
```

Rust 版的 C/C++ 介面需要外部前綴提供相符的 `include/nng/nng.h`。若預編譯 crate
動態連結原生 NNG，前綴須提供 `lib/libnng.so`，執行環境也需能找到該共享庫。

`nng` 是供 Cargo 使用的 library crate。`cargo build --release -p nng --features ffi-module`
會產生 `target/release/libnng.rlib`；相依 crate 和 `nng-sys` 執行原生 NNG
CMake 安裝的輸出位於 Cargo 建置目錄。可另用 CMake 安裝原生產物，並將 Rust rlib
及同批相依 rlib 一起放入選定的外部前綴，供 `NNGIPC_ROOT` 使用。

```text
<NNGIPC_ROOT>/
  include/nng/nng.h
  lib/libnng.rlib
  lib/libnng_sys-*.rlib
  lib/liblog-*.rlib
  lib/libnng.a 或 lib/libnng.so*
```

上述前綴提供預編譯產物，Rust 編譯器以 `.rlib` 為輸入。如果要改由 Cargo 從外部
原始碼建置，`path` dependency 應指向含 `Cargo.toml` 的 `nng/` 目錄，並保留它所需的
`../nng-sys/` 原始碼。

Rust 程式可將 `rust/` 當作 Cargo path dependency，使用 `PublishHandler`、
`SubscribeHandler`、`RequestHandler` 和 `ResponseHandler`。訂閱以前綴比對訊息
開頭的位元組。Rust forwarder 沿用上行 SUB、下行 PUB 的 IPC 拓撲。

| C/C++ 功能 | Rust 模組 |
| --- | --- |
| 發布、訂閱、請求、回覆 | `publish_handler.rs`、`subscribe_handler.rs`、`request_handler.rs`、`response_handler.rs` |
| AIO context、回呼與停止 | `aio_worker.rs` |
| IPC 目錄、socket 路徑與 Proxy | `ipc_config.rs`、`ipc_path.rs`、`pubsub_forwarder.rs` |
| 命令、字串緩衝、單次 timer 與程序鎖 | `utils.rs` |
| 公開介面與建置 | `lib.rs`、`Cargo.toml`、`CMakeLists.txt` |

CMake 以 `NNGIPC_DIR_PATH` 設定預設 socket 目錄，執行 Rust forwarder 時也可用同名
環境變數指定。交叉建置請設定 CMake toolchain 及 `NNGIPC_RUST_TARGET`，例如
`aarch64-unknown-linux-gnu`，並備妥該 Rust target 的標準函式庫。

#### 從 C/C++ 使用 Rust 版

`BUILD_RUST=ON` 隨上述建置一起提供 C/C++ 介面。安裝後，C 和 C++ 都可
include `nngipc.h`，連結 `libnngipc_handler_rust.so`。
公開標頭為 `nngipc.h`，以及 `nngipc/` 下的 `NngIpcAioWorker.h`、
`NngIpcConfig.h`、`NngIpcPath.h`、`NngIpcPublishHandler.h`、`NngIpcRequestHandler.h`、
`NngIpcResponseHandler.h` 和 `NngIpcSubscribeHandler.h`。

透過 `add_subdirectory` 整合到同一個 CMake 建置時，以
`target_link_libraries(app PRIVATE nngipc_handler_rust)` 連結。外部 NNG 的標頭與
共享庫會透過最外層 CMake 設定的 `nng` target 傳入。

將安裝目錄的 `include/` 和 `lib/` 加入編譯與連結搜尋路徑，並連結
`-lnngipc_handler_rust`。C++ 保留 `llt::nngipc` 的既有類別與呼叫方式，切換時請用這組
標頭重新編譯。C 可用各標頭內的 `nngipc_*` 函式操作 opaque handle，並在用完後
呼叫對應的 `*_destroy`。使用外部 NNG 時，編譯呼叫端也要加入該 NNG 的
`include/` 路徑。若呼叫端直接使用 NNG API 建立 socket 給 `AioWorker`，
請連結同一套外部 NNG。

#### 本機 Rust 測試

`rust/checks/` 存放本機 IPC 測試，並由 Git 忽略。備妥測試檔後，設定 CMake 時加上
`-DBUILD_TESTS=ON`，再進入對應的建置目錄執行 `ctest --output-on-failure`。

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
