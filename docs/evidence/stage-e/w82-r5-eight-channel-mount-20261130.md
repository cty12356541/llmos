# W82-R5 八通道挂载与失败闭合实证

- **证据 ID**：`w82-r5-eight-channel-mount-20261130`
- **任务 / 波次 / 车道**：`W82-R5-INT-E2E` / Wave `W82-R5`（集成分支 `feat/w82-wave5-eight-channel-mount`，基线 `bd411c1c419ad08488cd6fb6d9b12570734ae41f`）
- **日期**：`2026-11-30`
- **保障等级与状态**：`H4`（单机 macOS arm64 真实 `system-control-daemon` + Python/TypeScript 客户端；目录提供 8 个服务名，三新服务方法为失败闭合，**不是**成功调用）
- **依据**：[ADR-0028](../../management/adrs/0028-w82-int-service-authorization-and-wire-binding.md)（维持 `ACCEPTED`，本证据不晋升 `VERIFIED`）

---

## 1. 集成方式

Stage 2A（daemon）与 Stage 2B（SDK）都停在基线 `bd411c1c4` 的未提交工作区。集成树从该提交新建，分别 `git apply` 两份脏 diff，并复制未跟踪源文件。写集不相交，无冲突。未复制 `.cargo-target-*`。`CARGO_TARGET_DIR` 固定为集成工作树自己的 `target/`。

本证据只覆盖这次集成树上重新执行的命令。Stage 2 车道自己的回执不在这里重复计为新证据。

## 2. 实机环境

- `Darwin 25.6.0` / `macOS 26.6.2 (25G83)` / `arm64`
- `rustc 1.99.0 (b940084d7 2026-09-28)`
- 集成工作树 `.venv`：CPython 3.13.12，`pynacl 1.6.2`，`protobuf 6.33.4`，`pytest 9.2.0`（未安装 `pytest-asyncio`）
- TypeScript 使用主检出的 `node_modules/.bin/tsx` 与 `tsc`，工作目录是集成树

## 3. 命令与结果

| # | 命令 | 退出码 | 结果 |
|---|---|---:|---|
| 1 | `cargo test -p nlos-system-control --features daemon --test daemon_eight_channel_mount -- --test-threads=8` | 0 | `2 passed` |
| 2 | `cargo test -p nlos-system-control --features daemon --lib -- --test-threads=8` | 0 | `76 passed` |
| 3 | `cargo test -p nlos-driver-llm-http --lib -- --test-threads=8` | 0 | `10 passed` |
| 4 | `cargo fmt --all -- --check` | 0 | 零差异 |
| 5 | `cargo clippy -p nlos-system-control --features daemon --all-targets -- -D warnings` | 0 | 零警告 |
| 6 | `cargo clippy -p nlos-driver-llm-http --all-targets -- -D warnings` | 0 | 零警告 |
| 7 | `.venv/bin/python -m unittest sdk/python/tests/test_adr0028_sdk_clients.py sdk/python/tests/test_sabi_v1_1_clients.py` | 0 | `17` tests OK |
| 8 | `tsx sdk/typescript/test/adr0028_sdk_clients.ts` | 0 | 进程退出 0 |
| 9 | `tsc --noEmit --pretty false` | 0 | 零诊断 |
| 10 | `tsx tests/conformance/ipc/sabi_v1_1_typescript.ts` | 0 | `ALL 12 SUITES PASSED` |
| 11 | `.venv/bin/python tests/conformance/ipc/sabi_v1_1_python.py` | 0 | `ALL 7/7 SABI v1.1 CONFORMANCE CASES PASSED` |
| 12 | `tsx tests/conformance/ipc/w82_r5_eight_channel_live.ts` | 0 | 见 §4 原文 |
| 13 | `.venv/bin/python tests/conformance/ipc/dogfood_qq_agent_v1_1.py` 与 `.venv/bin/python -m pytest tests/conformance/ipc/dogfood_qq_agent_v1_1.py -q --tb=short` | 0 | pytest `1 passed`；默认探针见 §4 |

额外观察：`.venv/bin/python -m pytest sdk/python/tests -q` 为 `47 passed, 10 failed`。失败的 10 项都在 `sdk/python/tests/test_principal_session.py`，且报告 `PytestUnknownMarkWarning: Unknown pytest.mark.asyncio`。本环境没有 `pytest-asyncio`，这 10 项没有作为异步测试执行。它们不在 Stage 2 的 17 项 unittest 门内，也不计为本轮回归失败。

## 4. 真实 daemon 上观察到的行为

挂载参数同时给出 `--enable-llm-gateway`、绝对路径且非符号链接的 wasm host、工具清单、workspace 根与 `--operator-key-file`。Python 与 TypeScript 都用同一把 Ed25519 种子做身份和 operator。三新服务客户端显式不携带能力槽（Python `capability_handles=()`）。SDK 默认槽在空会话表上会先被拒绝为 `session capability binding denied`，到不了方法级检查。

TypeScript 探针原文：

```text
[w82-r5-ts-live] PASS offered=system_control,channel,wait_control,operation_control,service_directory,llm_gateway,tool_sandbox,blob_reference account="LlmGateway caller has no provisioned account" proof="command proof source is not a resolved session capability"
```

Python 挂载用例与 dogfood 默认探针观察到同一组事实：

1. `ServiceDirectory.negotiate` 提供上述 8 个服务名。未挂载配置下，三新服务仍是 `NOT_SUPPORTED`。
2. 已冻结路径成功：`create_channel(64 KiB)` 返回 16 字节 id；`list_waits` 为空；随机 operation id 的 `query` 返回 `NOT_FOUND`。
3. 不带 signer/scope 的 mint 在客户端失败，码 `MISSING_COMMAND_PROOF`，请求不到 daemon。
4. 带证明的 `query_budget`、`llm_chat`、`attenuate_budget` 都是 `RIGHTS`，detail 含 `no provisioned account`。空 `PriceRegistry` 与未注册 child 都在这条账户检查之后，本轮 socket 到不了。
5. `list_tools` 是 `RIGHTS`。清单里的 host 内容是 `not-executed`，本轮没有调用 `invoke_tool`。
6. 带证明的 mint 与 release 是 `RIGHTS`，detail 为 `command proof source is not a resolved session capability`。会话槽表没有注册任何 `CapabilityId`，源检查先于签名校验。本轮没有在 socket 上证明命令签名被验证或被拒绝。
7. 未知 id 的 `read_reference` 是 `NOT_FOUND`，detail 含 `unavailable`。读路径不带命令证明。
8. dogfood 核心段非空非注释行数为 `248`（上限 250）。默认路径只跑上述证明探针。`NLOS_DOGFOOD_EXPECT_FULL=1` / `--full` 仍指向未挂载 daemon 上的语音笔记全路径，本轮没有跑，也不能成功。

## 5. 不构成 VERIFIED 的缺口

- 没有成功的 `llm_chat`、`query_budget`、`attenuate_budget`、`mint_reference`、`release_reference` 或 `invoke_tool`。
- socket 没有 `register_service_capability_slot`。operator root 即使随 `--operator-key-file` 签发，也不会自动进入会话槽表，而且 `purpose_digest = None` 的根按 ADR-0028 决策 1A 不能授权三新服务。
- CLI 没有 `--operator-purpose-digest`，尽管 `DaemonOptions::with_operator_purpose_digest` 已存在。
- 空价格表、子账户恢复、`PreparedToolInput` materializer、工具终态唤醒 `WaitAuthority`、以及只对已认证会话桥接的 `OperationControl.cancel`，都仍是 Stage 2 留下的缺口。
- 未跑：`cargo test -p nlos-system-control --features daemon` 的全部测试目标、`nlos-capability` / `nlos-wasm-sandbox` / `nlos-compat-shim`、schema generate/check、golden immutability、`run_road_e001_upgrade_matrix.py`、Linux/Windows。`H8 = 0`。

因此 ADR-0028 保持 `ACCEPTED`。
