# Support Rust

Rust 版提供 `nngipc` crate、`nngipc_pubsub_forwarder` 及供 C/C++ 使用的 `libnngipc_handler_rust.so`。建置需要 Rust/Cargo 1.82 以上及 C/C++ 工具鏈。若 Cargo 在其他位置，可設定 `-DCARGO_EXECUTABLE=<路徑>`。

下列指令請在 IPC-with-cht 根目錄執行。使用交叉編譯工具鏈時，請參考 [Support cross-compile](../Readme.md#support-cross-compile)。

## 使用 submodule 的 NNG

此模式透過 `third_party/nng-rs` 靜態連結鎖定的 NNG 2.1.0。

```sh
git submodule update --init --recursive -- third_party/nng-rs
cmake -S . -B build/rust \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=ON \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/rust"
cmake --build build/rust --parallel
cmake --install build/rust
```

## 使用外部 NNG

所有外部模式都需要前綴下的 `include/nng/nng.h`。以 `NNGIPC_NNG_ROOT` 指定前綴時，CMake 會依其中的檔案選擇以原始碼建置 Rust bindings 或載入預編譯 crate。

### 原生共享庫

準備符合目標架構的 NNG 2.1 以上的 2.x 標頭及 `lib/libnng.so`，並在建置主機安裝 `libclang`。Cargo 使用 nng-rs 的 Rust 原始碼產生 bindings，執行時需提供同一套 NNG 共享庫。

```sh
git submodule update --init -- third_party/nng-rs
cmake -S . -B build/rust-external \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_NNG_ROOT=/path/to/nng-2.x \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/rust-external"
cmake --build build/rust-external --parallel
cmake --install build/rust-external
```

### 預編譯 Rust crate

外部安裝目錄可放入已啟用 `ffi-module` 的 `lib/libnng.rlib` 及其依賴。請以相同 Rust 編譯器版本及相同 target 建置這些檔案。

自行準備時，可在已初始化巢狀 submodule 的 `third_party/nng-rs` 內執行 `cargo build --release -p nng --features ffi-module`。將 `libnng.rlib`、同批相依 rlib 與原生 NNG 的標頭和庫放到下列位置。交叉編譯時另加 `--target <Rust target>`，並使用目標平台的工具鏈。

```text
<前綴>/
  include/nng/nng.h
  lib/libnng.rlib
  lib/libnng_sys-*.rlib
  lib/liblog-*.rlib
  lib/libnng.a 或 lib/libnng.so*
```

```sh
cmake -S . -B build/rust-prebuilt \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_NNG_ROOT=/path/to/nng-rust \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/rust-prebuilt"
cmake --build build/rust-prebuilt --parallel
cmake --install build/rust-prebuilt
```

可用 `NNGIPC_NNG_RLIB` 指定 crate 的完整路徑，用 `NNGIPC_NNG_RLIB_DEPS_DIR` 指定相依 rlib 目錄。若 crate 動態連結 NNG，也須提供 `lib/libnng.so` 與執行時使用的版本化共享庫。預編譯模式可以直接用於尚未初始化 submodule 的 repo。

三種模式都會安裝 forwarder、wrapper 共享庫與 ipchandler 的 C/C++ 標頭。內建模式會另外安裝 NNG 標頭。

## 在 Rust 程式中使用

先初始化 nng-rs 及其巢狀 submodule，再於應用程式的 `Cargo.toml` 加入 `rust/` 的路徑。路徑以應用程式的 `Cargo.toml` 所在目錄為基準。

```toml
[dependencies]
nngipc = { path = "../IPC-with-cht/rust" }
```

應用程式可使用 `PublishHandler`、`SubscribeHandler`、`RequestHandler` 與 `ResponseHandler`。以下是連到 Proxy 上行的發布範例。

```rust
use nngipc::{default_ipc_directory, PublishHandler};

fn main() -> std::io::Result<()> {
    let mut publisher =
        PublishHandler::create(default_ipc_directory(), "pubsub_proxy_front.sock", false)?;
    publisher.append(b"demo/hello")?;
    publisher.send()
}
```

開始收發前請先 [啟動 Proxy](../Readme.md#使用-proxy-pubsub)。Rust forwarder 可在啟動時用 `NNGIPC_DIR_PATH` 環境變數指定 IPC 目錄。Rust 呼叫端需將相同的目錄傳給 handler。

## 使用 Rust 版的 C ABI

程式引入 `<nngipc.h>` 並連結 `libnngipc_handler_rust.so`。C 使用標頭中的 `nngipc_*` 函式操作 handle，並在用完後呼叫對應的 `*_destroy`。切換至 Rust 版時，請使用安裝的標頭重新編譯 C/C++ 呼叫端。

使用 `add_subdirectory` 整合時，加入包含最外層 `CMakeLists.txt` 的 IPC-with-cht 目錄，並選擇 `BUILD_C=OFF`、`BUILD_RUST=ON`，再連結 CMake target。

```cmake
add_subdirectory(path/to/IPC-with-cht ipc-with-cht)
target_link_libraries(app PRIVATE nngipc_handler_rust)
```

使用安裝產物時，加入安裝目錄的 `include/` 和 `lib/`，並連結 `-lnngipc_handler_rust`。以下以內建 NNG 的安裝目錄和既有的 `app.c` 為例。

```sh
prefix="$PWD/target/rust"
cc -std=c11 app.c -I"$prefix/include" -L"$prefix/lib" -lnngipc_handler_rust -o app
LD_LIBRARY_PATH="$prefix/lib" ./app
```

C++ 程式可繼續使用 `llt::nngipc` 的類別。使用外部 NNG 時，C++ 編譯指令也應加入外部 NNG 的 `include/`。若呼叫端直接使用外部 NNG 的 API，須連結與 wrapper 相同的 NNG。
