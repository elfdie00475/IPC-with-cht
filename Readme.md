
## 下載

```sh
git clone --recurse-submodules https://github.com/elfdie00475/IPC-with-cht.git
cd IPC-with-cht
```

已經下載時，在 repo 根目錄執行下列指令。VS Code 可使用 **Terminal → New Terminal** 開啟終端機

```sh
git submodule update --init --recursive
```

## Support C/C++

獨立建置預設選擇 C/C++ 版（`BUILD_C=ON`、`BUILD_RUST=OFF`、`BUILD_WITH_NNG=ON`）。它使用 `third_party/nng` 內的 NNG 1.11.0，提供 C++17 的 `llt::nngipc` 介面、`libnngipc_handler.so` 與 PubSub forwarder。[C/C++ 建置、安裝與連結方式](c/Readme.md)

## Support Rust

以 `BUILD_C=OFF`、`BUILD_RUST=ON` 選擇 Rust 版。內建模式使用 `third_party/nng-rs` 鎖定的 NNG 2.1.0。Rust 程式可使用 `nngipc` crate。C 或 C++ 程式可使用同一套標頭路徑，連結 Rust 版提供的 `libnngipc_handler_rust.so`。[Rust 建置、安裝及 C/C++ 呼叫方式](rust/Readme.md)

`BUILD_C` 與 `BUILD_RUST` 互斥。`BUILD_WITH_NNG=ON` 使用 submodule，`OFF` 使用外部 NNG。外部安裝位置以 `NNGIPC_NNG_ROOT` 指定，也可使用 `NNGIPC_ROOT`。首次配置若指定外部前綴且省略 `BUILD_WITH_NNG`，就會選用外部模式。

建置目錄由 `cmake -B` 決定。獨立建置預設安裝到 repo 的 `target/`，可用 `CMAKE_INSTALL_PREFIX` 指定其他目錄。切換實作、NNG 來源或目標架構時，請使用各自的建置與安裝目錄。

## Support cross-compile

在 IPC-with-cht 根目錄執行以下指令。將 `TOOLCHAIN_FILE` 設為目標平台的 CMake 工具鏈檔案，該檔案定義交叉編譯器及所需的 sysroot。使用外部 NNG 時，標頭與程式庫都須對應目標平台。

### C/C++（AArch64）

```sh
TOOLCHAIN_FILE=/path/to/aarch64-toolchain.cmake
NNG_ROOT=/path/to/aarch64-nng-1.x
cmake -S . -B build/c-arm64 \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN_FILE" \
    -DBUILD_C=ON -DBUILD_RUST=OFF -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_NNG_ROOT="$NNG_ROOT" \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/c-arm64"
cmake --build build/c-arm64 --parallel
cmake --install build/c-arm64
```

`NNG_ROOT` 指向為目標平台建置的 NNG 1.x 安裝目錄。目標系統執行時，動態連結器須能找到相容的 `libnng.so.1` 及安裝的 `libnngipc_handler.so`。若使用 submodule 的 NNG，設定 `BUILD_WITH_NNG=ON` 並省略 `NNGIPC_NNG_ROOT`。

### Rust（AArch64 GNU/Linux）

準備主機上的 Rust/Cargo 及 `aarch64-unknown-linux-gnu` 的 Rust 標準函式庫。使用 rustup 時可執行 `rustup target add aarch64-unknown-linux-gnu`。

```sh
TOOLCHAIN_FILE=/path/to/aarch64-toolchain.cmake
cmake -S . -B build/rust-arm64 \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN_FILE" \
    -DBUILD_C=OFF -DBUILD_RUST=ON -DBUILD_WITH_NNG=ON \
    -DNNGIPC_RUST_TARGET=aarch64-unknown-linux-gnu \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/rust-arm64"
cmake --build build/rust-arm64 --parallel
cmake --install build/rust-arm64
```

使用外部 NNG 時，依 [Rust 安裝指南](rust/Readme.md#使用外部-nng) 提供相同目標架構的 NNG 2.1 以上的 2.x 程式庫。使用預編譯 Rust crate 時，Rust 編譯器版本與 target 也要相同。

## 使用 Proxy PubSub

先啟動所選版本的 `nngipc_pubsub_forwarder`。以下使用 C/C++ 版範例的安裝路徑。Rust 版可將路徑換成 `./target/rust/bin/nngipc_pubsub_forwarder`。

```sh
./target/c/bin/nngipc_pubsub_forwarder pubsub_proxy_front.sock pubsub_proxy_back.sock
```

- Publisher 連到上行 `pubsub_proxy_front.sock`。
- Subscriber 連到下行 `pubsub_proxy_back.sock`，以訊息開頭的位元組比對訂閱前綴。
- 傳入兩個不同的檔名。IPC 目錄預設為 `/tmp/nngipc/`，可在建置時用 `-DNNGIPC_DIR_PATH=<目錄>` 指定。所有程序須使用同一個 IPC 目錄。

## 為什麼移除直連型 PubSub

直連模式由 Publisher 呼叫 `nng_listen()`，Subscriber 撥號連到同一個 IPC 位址。一個位址只能有一個 listener，第二個 Publisher 嘗試監聽時會遇到位址已被使用的錯誤，因此多個程序無法共用同一個發布通道。

Proxy 模式由 forwarder 監聽上行與下行兩個 IPC 位址，將上行收到的訊息轉送到下行。多個 Publisher 可以一起連到上行，多個 Subscriber 可以一起連到下行，再依各自的訂閱前綴接收訊息。
