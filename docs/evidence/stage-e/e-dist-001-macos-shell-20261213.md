# macOS 桌面壳的本地试制与验包

2026-12-13 · `DEL-DIST-PREFLIGHT` 与 `DEL-DIST-MIN` · H3 · macOS arm64

**在本机生成了一个可核对内容的应用包。** 包内有工作站前端、桌面可执行文件、图标和元数据。守护进程、CLI、应用及用户身份仍需单独提供。未做启动、安装、卸载、回滚或商业发行验收。[阶段 E](../../management/stage-e-progress.md)的原生发行与独立试用条件保持开放。

## 01　最低版本声明

在 `0f75f150f` 的洁净副本上构建时，`Info.plist` 采用默认最低版本 10.13，arm64 可执行文件的 `LC_BUILD_VERSION` 要求 11.0。将 [Tauri 配置](../../../desktop/src-tauri/tauri.conf.json)中的 `bundle.macOS.minimumSystemVersion` 显式设为 `11.0`，保留 `bundle.active=false`。第二次构建只替换此文件，配置 SHA-256 为 `61c4ce47b833d82f0576a4fb711eae50e2946859c5825c97b83e25bfdd012f19`。

| 检查 | 第一次 | 修改后 |
|---|---|---|
| `LSMinimumSystemVersion` | 10.13 | 11.0 |
| Mach-O `minos` / SDK | 11.0 / 26.5 | 11.0 / 26.5 |
| 可执行文件 / 图标 | 保存基准 | 两者逐字节一致 |
| 前端打包 | Vite 体积警告 | 相同警告，主脚本 585.47 kB，gzip 168.77 kB |

版本字段对所有 macOS 构建生效，包括未来的 Intel 包。本次仅检查本机产出的 arm64 包，未验证 Intel 或 macOS 11 的运行兼容性。构建使用 `--no-sign`，链接器仍写入 ad-hoc 签名，未使用 Developer ID，未经公证。

## 02　复验命令

环境为 macOS 26.6.2、Rust 1.99.0、Node 26.3.0、npm 11.16.0 与 Tauri CLI 2.11.5。在独立副本的仓库根目录执行，预先准备锁文件对应的 npm 和 Cargo 缓存。不传覆盖参数时仓库仍默认关闭打包。

```bash
(
  set -e
  sh desktop/scripts/build-trial-bundle.sh --check-only
  cd desktop
  npm ci --ignore-scripts --offline --no-audit --no-fund
  tmp="$(mktemp -d)"
  trap 'rm -f "$tmp/bundle.json" && rmdir "$tmp"' EXIT
  printf '%s\n' '{"bundle":{"active":true,"icon":["icons/icon.png","icons/icon.ico"]}}' > "$tmp/bundle.json"
  CARGO_BUILD_JOBS=3 ./node_modules/.bin/tauri build --no-sign --bundles app \
    --config "$tmp/bundle.json" -- --offline --locked
  bundle=src-tauri/target/release/bundle/macos/llmos-task-manager.app
  cd "$bundle"
  plutil -lint Contents/Info.plist
  plutil -p Contents/Info.plist
  file Contents/MacOS/llmos-desktop
  otool -l Contents/MacOS/llmos-desktop | grep -A5 LC_BUILD_VERSION
  otool -L Contents/MacOS/llmos-desktop
  shasum -a 256 Contents/Info.plist Contents/MacOS/* Contents/Resources/*
)
```

常规试制脚本见[本机试用说明](../../developers/quickstart-trial.md#41-预检模式与完整本地打包命令)。本次仅用脚本做预检，随后直接指定 `app` 构建，未制作 DMG。

## 03　内容与校验

应用标识为 `io.github.cty12356541.llmos-task-manager`，版本为 `0.1.0`。包里有三个普通文件，无符号链接。可执行文件为 18,499,056 字节，13 项直接动态依赖均为系统路径。以下摘要对应本次输出，其他机器重建可能因工具链或路径不同而改变。

```text
4c0fa2fe3acea72abb0e95c10bea7f6dd76872be503734117d95fb7c4959950f  Contents/Info.plist
402448e073803679084ae54c0f898cf3c553e4bc691cea23a80dd64cd46be0f9  Contents/MacOS/llmos-desktop
60f11a48b72ec051ace380fca04053096c3bb01cc46e04da645ef1dc8ef826e6  Contents/Resources/llmos-task-manager.icns
```

从本次 Mach-O 偏移 10,225,250 处提取 141,830 字节的 Brotli 数据。解压后得到 585,473 字节，与另一份独立 Vite 构建的 `index-DtOUgtuq.js` 逐字节相同。偏移、长度和摘要只适用于本次二进制。

```text
c85c9a2915215d44ee696238a2b49c2141f9e70bf2c9567f95e3f903eafcc6d9  index-DtOUgtuq.js
0f1938599bfb6abec984afc3dcb28e719df0f82a32a6f66d890bf729e01b2cc6  llmos-task-manager-0.1.0-macos-arm64-trial.zip
```

集成人以 `ditto -c -k --norsrc --keepParent` 归档到仓库外。解压后复核目录、可执行位、三份文件摘要及嵌入脚本。独立复核者另查原始包的架构、最低版本、布局与直接依赖。桌面功能的既有验证范围见[原号查证](../stage-d/d-ipc-002-command-ownership-20261213.md)与[命令面板预览](../stage-d/d-omnibar-002-desktop-preview-20261213.md)。
