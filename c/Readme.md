# Support C/C++

C/C++ 版提供 C++17 的 `llt::nngipc` 介面。使用純 C 呼叫程式時，可選擇 [Rust 版的 C 介面](../rust/Readme.md#使用-rust-版的-c-abi)。

下列指令請在 IPC-with-cht 根目錄執行。使用交叉編譯工具鏈時，請參考 [Support cross-compile](../Readme.md#support-cross-compile)。

## 使用 submodule 的 NNG

```sh
git submodule update --init -- third_party/nng
cmake -S . -B build/c \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=ON -DBUILD_RUST=OFF -DBUILD_WITH_NNG=ON \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/c"
cmake --build build/c --parallel
cmake --install build/c
```

## 使用外部 NNG

外部前綴須包含 NNG 1.x 的標頭（包含 `include/nng/nng.h` 和 `include/nng/protocol/pubsub0/pub.h`）及符合目標架構的 `lib/libnng.so`。此模式可直接用於尚未初始化 submodule 的 repo。

```sh
cmake -S . -B build/c-external \
    -DCMAKE_BUILD_TYPE=Release \
    -DBUILD_C=ON -DBUILD_RUST=OFF -DBUILD_WITH_NNG=OFF \
    -DNNGIPC_NNG_ROOT=/path/to/nng-1.x \
    -DCMAKE_INSTALL_PREFIX="$PWD/target/c-external"
cmake --build build/c-external --parallel
cmake --install build/c-external
```

兩種模式都會安裝 `include/nngipc.h`、`include/nngipc/`、`lib/libnngipc_handler.so` 和 `bin/nngipc_pubsub_forwarder`。內建模式也會安裝 NNG 的共享庫及標頭。使用外部 NNG 時，應用程式建置需取得外部 NNG 的標頭，執行環境也須提供同一版本的共享庫。

## 在應用程式中使用

C++ 程式引入 `<nngipc.h>`，即可使用 `PublishHandler`、`SubscribeHandler`、`RequestHandler` 和 `ResponseHandler`。使用 `add_subdirectory` 整合時，加入包含最外層 `CMakeLists.txt` 的 IPC-with-cht 目錄，再連結 CMake target `nngipc_handler`。

```cmake
add_subdirectory(path/to/IPC-with-cht ipc-with-cht)
target_link_libraries(app PRIVATE nngipc_handler)
```

使用安裝產物時，加入安裝目錄的 `include/` 與 `lib/`，並連結 `-lnngipc_handler`。以下以內建 NNG 的安裝目錄和既有的 `app.cpp` 為例。

```sh
prefix="$PWD/target/c"
c++ -std=c++17 app.cpp -I"$prefix/include" -L"$prefix/lib" -lnngipc_handler -o app
LD_LIBRARY_PATH="$prefix/lib" ./app
```

若使用外部 NNG，編譯時也加入外部 NNG 的 `include/`，執行時讓動態連結器可以找到它的 `lib/`。程式若直接呼叫 NNG API，也要連結 `-lnng`。

使用 PubSub 時，請先 [啟動 Proxy](../Readme.md#使用-proxy-pubsub)，再讓 Publisher 與 Subscriber 連到各自的通道。
