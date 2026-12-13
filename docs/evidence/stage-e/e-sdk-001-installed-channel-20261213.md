# Python wheel 安装后调用本机通道

2026-12-13 · `DEL-SDK-API` 与 `DEL-SDK-REVIEW` · 基线 `bf4ec9eea` · macOS arm64 · H4

**只安装 wheel 的 Python 客户端完成了一次真实写入。** 在同一台开发机上，客户端断开后重新认证，读回唯一一条 22 字节消息。服务和 SDK 均为本地构建。对照[语言等级](../../management/language-sdk-support-plan.md#2-支持一种语言的等级)，Python 的 SDK-3 仍为 `PARTIAL_PASS`。

## 01　最小交付边界

[验证器](../../../sdk/python/scripts/verify_wheel_daemon.py)复制 SDK、生成的协议绑定及打包元数据。在仓库外用临时副本构建 wheel，删除源码副本，再用本地依赖包安装到全新虚拟环境。解释器使用 `-I -B`，清除继承的 Python 路径、代理和模型配置。运行目录中带有测试服务的可执行文件和单文件[消费程序](../../../sdk/python/scripts/wheel_daemon_client.py)。检查所有已载入的 SDK 和协议模块来源，23 个模块均属该虚拟环境。

首次准备需要 Rust、Python、构建依赖及可用的依赖下载源。离线验证开始后仅使用本地 wheel、临时测试身份和实际认证的 Unix 套接字。程序按服务目录协商，再使用公开的 `ChannelClient`。临时环境在测试结束后清理。

| 检查 | 实际结果 |
|---|---|
| 换代后使用旧令牌写入 | 返回 `FENCED` 和 `DO_NOT_RETRY`，写入前后队列相同 |
| 代次 2 下按同键重复提交 | 第一次返回序号 1，第二次返回同序号和重放标记 |
| 主动断开再连接同一进程 | 收到一条记录，代次、序号及内容均匹配 |
| 依赖目录为空 | 安装退出 1，缺少 protobuf，不回退到联网安装 |
| 错误的服务就绪响应 | 独立复核用本机夹具验证失败退出 |
| 父环境注入无效的模块路径、代理及模型配置 | 新环境仍成功，未从父环境导入 SDK |

## 02　复验

按 [准备与验证步骤](../../../sdk/python/README.md#test-a-wheel-against-a-local-daemon)运行。工具链为 Rust 1.99.0、Python 3.12.13 和 3.13.12。构建和消费依赖见[测试依赖](../../../sdk/python/scripts/requirements-verify.txt)。另运行原有检查。

```sh
python -B -m pytest -p no:cacheprovider sdk/python/tests -q
python -B sdk/python/scripts/verify_wheel.py
```

原 SDK 测试 49 项通过，12 个生成模块逐字节一致，原导入检查 27 项通过。独立复核先重跑两次，再由集成人在补充 README 后以 3.12 运行一次、3.13 运行两次。README 进入包元数据，改动前后文件摘要不同。后三次的包摘要一致。

```text
nlos_sdk-0.1.0-py3-none-any.whl
sha256 fbce988c277b872487998a7815f4cf3e42befe5c340e7a327ba9cb631eeccdef
PASS service=channel generation=2 stale=FENCED retry=DO_NOT_RETRY
sequence=1 replayed=1 reconnected=1 received=1 bytes=22
```

[常规 CI](../../../.github/workflows/rust-cross-platform.yml)加入 Python 3.13 下三平台重跑。是否通过按对应提交的作业回执判断。Windows 命名管道和进程收尾与 Unix 分开验收，Windows 的终止动作不证明优雅退出。此项没有覆盖服务进程重启、全八通道挂载、第三方独立安装、注册表发布或长期支持。

## 03　隔离构建依赖与失败传播

2026-12-13 · `D13-CI-LOCK`、`D13-SDK-RECIPE` · 基线 `0f75f150f`

重跑时发现，单独升级 `setuptools` 和 `wheel` 会保留调用环境的 `packaging 25.0`，与清单指定的 `26.4` 不同。现在 CI 与[复验命令](../../../sdk/python/README.md#test-a-wheel-against-a-local-daemon)先创建空的构建环境，安装清单中的 7 个固定版本，再创建只消费 wheel 的独立环境。原环境保留 25.0，构建环境使用 26.4。正常退出和依赖缺失退出均已核对临时目录清理。

README 属于 wheel 元数据。第 02 节的摘要对应 `2d8c66e13`。本轮更新说明后，集成人用 Python 3.12.13 构建一次、3.13.12 两次，独立复核者用 3.13.12 再跑一次。四次都有相同的 23 项隔离导入和单条 22 字节通道结果。另存的开发包与这四份摘要一致。原 SDK 49 项、生成文件 12 项与导入 27 项重跑通过。

```text
nlos_sdk-0.1.0-py3-none-any.whl
sha256 8fe5e9918b394b5781d17fb4041543255478a70583d4160ad43637eb37ddd22a
```

[工作流](../../../.github/workflows/rust-cross-platform.yml)在工具准备成功且未取消时，允许 SDK、示例依赖获取和各自的检查分别回报结果。升级与树外构建须先取得示例依赖。任一步失败仍使作业失败。桌面端的 Rust 检查和测试使用 `--locked`。主工作区先前的测试命令保持原样，未据此推断所有步骤均锁定。

本地 `actionlint` 与 Bash 语法检查通过。为三个系统分支分别注入命令失败，42 处都传回原退出码。各目标的 7 个 Python 3.13 依赖包已核版本。路径分支模拟与下载检查不能替代 Windows、Linux 作业。上述摘要仅用于比对这批 macOS 本机构建。

## 04　区分平台归档差异与源码差异

2026-12-13 · `D13-SDK-EOL` 与 `D13-SDK-CONTENTS`

[首次推送](https://github.com/cty12356541/llmos/actions/runs/49067758083)的三平台 SDK 步骤均通过。Linux 和 macOS 报告第 03 节的包摘要，Windows 报告 `57890645a402064fe12db3c89a578b37cf3fb710faab0da8fedaf0a6242279ce`。这一轮另有[测试发现错误](./e-eco-002-isolated-builds-20261213.md)，整个工作流失败。

在同一台 Mac 上分别用 `core.autocrlf=true` 和 `false` 全新检出。固定解释器、打包依赖与归档时间，比较包内成员名和原始字节。可复现源码换行漂移，未在 Mac 上复现 Windows 的整个 ZIP 摘要。

| 本地对照 | 首轮提交 | [限定打包源为 LF](../../../.gitattributes)后 |
|---|---|---|
| 28 份构建输入 | 14 个手写模块、README 和 pyproject 换行不同 | 零差异 |
| 30 个 wheel 文件 | 14 个源码与 RECORD 不同，12 个生成模块一致 | 零差异 |
| 通道回执 | 三系统都仅收到 1 条消息 | 本机 3.12、3.13 各验证 1 条 |

已有工作目录可能保留以前的换行。复验用新检出目录，避免覆盖开发者的文件。[验证器](../../../sdk/python/scripts/verify_wheel_daemon.py)在安装前核对 14 个 SDK 模块与 12 个生成模块的路径集合和原始字节，不转换换行。另按文件路径排序，逐文件拼接小写 SHA-256、两个空格、成员路径和 LF，按 UTF-8 再算 SHA-256。分别统计 Python 源文件和所有普通文件。空目录、压缩方式、时间戳、归档顺序与平台属性不参与内容摘要。整包摘要仍单独输出。

```text
python_sources_sha256=99d7e09294d3af86b0b0f00629fd78482dc377a867454aca948791422929f618
contents_sha256=ce98022df43d67d032e72b3f36ca81f4ed02b21eddc7c66bf29e06b0774963ad
```

SDK 测试共 62 项通过，含 13 项新增[离线回归](../../../sdk/python/tests/test_wheel_contents.py)。这些用例核对丢失、新增、重复、换行变化、异常名称和目录，以及元数据与源码变更分别影响哪些摘要。缺失或改写 Python 源会使本次验收失败。元数据变化由全文件摘要显示，仍须结合输入和版本复核。摘要只用于本地构建的文件比对，不能据此确认发行身份。
