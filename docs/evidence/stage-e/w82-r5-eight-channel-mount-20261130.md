# W82-R5 八通道挂载、失败闭合与宿主预置

- **证据 ID**：`w82-r5-eight-channel-mount-20261130`
- **任务 / 波次 / 车道**：`W82-R5-INT-E2E` 与随后的宿主预置修复 / Wave `W82-R5`（集成分支 `feat/w82-wave5-eight-channel-mount`，Stage 3 基线 `bd411c1c419ad08488cd6fb6d9b12570734ae41f`，Stage 3 集成尖 `eb0dbf8cf922b4a6cfb51dbf112933c9fcf2146d`）
- **日期**：`2026-11-30`
- **保障等级与状态**：`H4`（单机 macOS arm64 真实 `system-control-daemon` + Python/TypeScript 客户端）。§4 是 Stage 3 的失败闭合。§6 是价格表为空、host 文件为 `not-executed` 时的预置记录。§7 是修复前的 live 矩阵：`llm_chat` 越过价格后为 `EFFECT_UNKNOWN`。§8 是白名单与 fixture invoke 矩阵：同一探针下 `llm_chat` 为 `NOT_SUPPORTED` / `provider does not offer this model`，`invoke_tool` 返回 JSON `42`。§9 在同一探针上把 `command_proof` 签名首字节翻转，mint 被拒绝，随后正确证明的 mint/read/release 仍成功，并修正 Windows 上不绝对的工具清单样例路径。`--register-llm-child` 仍让匹配选择器的 `attenuate_budget` 成功，子会话 `query_budget` 读到衰减账户；真实 `nlos-wasm-sandbox-host` 上 `list_tools` 返回一条 `echo`。错文件摘要的 mint 为 `INVALID_ARGUMENT`。
- **依据**：[ADR-0028](../../management/adrs/0028-w82-int-service-authorization-and-wire-binding.md)（§6 满足本车道的晋升条件，状态为 `VERIFIED`；§7.2 的 schema/golden、`ROAD-E-001`、三平台与 `invoke_tool` 成功路径仍未跑）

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

因此 Stage 3 当时把 ADR-0028 保持在 `ACCEPTED`。§6 闭合了槽注册、`query_budget` 与带证明的 blob mint/read/release；空价格表、未注册 child、真实工具执行、篡改证明负例、`ROAD-E-001` 与 Linux/Windows 仍未闭合。

## 6. 宿主预置修复（同日，真实 socket）

默认仍不发槽、不建账户。显式打开两项宿主开关后，daemon 从 `purpose_digest = None` 且持有 `DELEGATE` 的 operator root 委派三枚子能力，只登记进该主体之后新建的会话：

| 服务 | 固定槽 | purpose | target |
|---|---:|---|---|
| `llm_gateway` | 1 | `SHA-256("nlos/service-purpose/v1/llm_gateway")` | 根 namespace `[0;16]` |
| `tool_sandbox` | 2 | `SHA-256("nlos/service-purpose/v1/tool_sandbox")` | 根 namespace `[0;16]` |
| `blob_reference` | 3 | `SHA-256("nlos/service-purpose/v1/blob_reference")` | workspace namespace 精确匹配 |

`READY` 行追加 `service_caps=service:slot:capability_id_hex:generation`。槽号不是能力 id；blob 证明里的 source id 与 generation 来自这行。operator root 本身不进槽。`--provision-llm-root` 不从线上读限额：认证主体等于 operator 时，第一次网关调用按宿主常量创建根账户（`api_calls = 10000`，prompt/completion 各 `1000000`，total `2000000`，cost `1000000000` microcredits，namespace `[0;16]`，domain `nlos-llm-root-v1`）。未注册 child 不创建。`--llm-model-price <MODEL>` 可装一张版本 1、双向 1 microcredit/ktoken 的价格；本轮 live 探针没有传它。

本轮命令（`CARGO_TARGET_DIR` 为集成树 `target/`，TypeScript 用主检出 `node_modules/.bin/tsx`）：

| 命令 | 退出码 | 结果 |
|---|---:|---|
| `cargo fmt -p nlos-system-control` 后 `cargo clippy -p nlos-system-control --features daemon --all-targets -- -D warnings` | 0 | 零警告 |
| `cargo test -p nlos-system-control --features daemon --test daemon_eight_channel_mount -- --test-threads=8` | 0 | `3 passed`（含未预置时仍是 `no provisioned account`） |
| `tsx tests/conformance/ipc/sabi_v1_1_typescript.ts` | 0 | `ALL 12 SUITES PASSED` |
| `.venv/bin/python tests/conformance/ipc/sabi_v1_1_python.py` | 0 | `ALL 7/7 SABI v1.1 CONFORMANCE CASES PASSED` |
| `tsx tests/conformance/ipc/w82_r5_eight_channel_live.ts` | 0 | 见下方原文 |
| `.venv/bin/python -m pytest tests/conformance/ipc/dogfood_qq_agent_v1_1.py::test_qq_agent_v1_1_dual_process_dogfood_e2e -q --tb=short` | 0 | `1 passed`；mint id 16 字节，read 5 字节，`released=true`，`query_remaining_api_calls=10000` |

TypeScript live 原文：

```text
[w82-r5-ts-live] PASS offered=system_control,channel,wait_control,operation_control,service_directory,llm_gateway,tool_sandbox,blob_reference query_budget=ok llm_chat="gateway model has no supported price" attenuate="LlmGateway child session is not registered" list_tools="12:tool sandbox: Host(StderrLimit)" mint=ok read=ok release=ok
```

方法矩阵（预置开关打开、价格表为空、host 文件为 `not-executed`）：

| 方法 | 结果 | 观察 |
|---|---|---|
| 八个 `negotiate`、`list_waits`、未知 operation `query` | 通过 | 冻结通道仍可调用；`list_waits` 为空；operation 为 `NOT_FOUND` |
| 无 signer 的 mint | 客户端拒绝 | `MISSING_COMMAND_PROOF` |
| 有证明但 `capability_handles` 为空的 mint | `RIGHTS` | `command proof source is not a resolved session capability` |
| `query_budget` | 通过 | 返回 limit 与 remaining |
| `llm_chat` `local-qwen` | `NOT_SUPPORTED` | `gateway model has no supported price`；不是 `no provisioned account` |
| `attenuate_budget` | `NOT_FOUND` | `LlmGateway child session is not registered`；没有从线上选择器造 child |
| `list_tools` | 宿主错误 | `12:tool sandbox: Host(StderrLimit)`；不是 `RIGHTS`，也不是 `binding denied` |
| blob mint / read / release | 通过 | `probe.bin` 5 字节，`max_chunk_bytes=64`，`valid_until` 为当前时间加 60 秒；read 返回 5 字节后 release |

`cargo fmt --all -- --check` 退出 0。未跑、因此不计入本晋升：`nlos-system-control` lib、`nlos-driver-llm-http`、带 `--llm-model-price` 的真实 `llm_chat`、已注册 child 的 `attenuate_budget`、`invoke_tool`、篡改 `command_proof` 的负例、schema/golden、`ROAD-E-001`、Linux/Windows。`H8 = 0`。`NLOS_DOGFOOD_EXPECT_FULL=1` 没有跑。

本节矩阵对应价格表为空、host 文件内容为 `not-executed`。修复前的价格与 catalog 矩阵见 §7。当前矩阵见 §8。

## 7. 价格、宿主 child 与真实 wasm host（同日，修复前）

本节记录修复前的观察。当前矩阵见 §8。

§6 的两项预置开关保持打开。本轮再加三项宿主配置。wire 不能登记 child，`purpose_digest = None` 的根仍然不能授权三新服务。

| 开关 | 作用 |
|---|---|
| `--llm-model-price local-qwen` | 装入版本 1、`max_output_tokens = 1024`、`NoReasoning`、双向 1 microcredit/ktoken 的价格。探针请求 `maxOutputTokens = 16`。报价要求 `1..=1024`，传 0 会在价格查找之后变成 `invalid gateway request` |
| `--register-llm-child <APP>:<PROCESS>:<GENERATION>:<SESSION>` | daemon 启动时把该身份登记为 operator 的受管子会话。选择器只查找。父进程 id 与子进程 id 不同，避免合成同一个 runtime caller。`READY` 追加 `llm_child=app:process:generation:session`，未登记时为 `none` |
| `--wasm-sandbox-host` | 指向本树 `nlos-wasm-sandbox-host`（`cargo build -p nlos-wasm-sandbox --bin nlos-wasm-sandbox-host`，模式 `0755`）。清单工件是只导出 `__nlos_tool_catalog__` 的 WAT，目录项为 `echo` / `READ_ONLY`。`invoke_tool` 不调用：清单里的 `run` 入口没有可执行包 |

父账户在衰减之后 `query_budget` 仍是 limit 与 remaining 的 `api_calls = 10000`。子授权是独立账户；父查询只扣聊天报价的 pending 与已结算消耗，不扣尚未消费的子限额。子查询看到的 limit 与 remaining 都是 `1`。错会话和空选择器仍是 `NOT_FOUND`，detail 含 `not registered`。

错文件摘要：把 `sha256("probe")` 的首字节翻转后 mint，返回 `INVALID_ARGUMENT`（2），detail 含 `differs from its mint-time commitment`。随后用正确摘要的 mint/read/release 仍成功。这不是篡改 `command_proof` 的负例。

本轮命令（`CARGO_TARGET_DIR` 为集成树 `target/`，TypeScript 用主检出 `node_modules/.bin/tsx`）：

| 命令 | 退出码 | 结果 |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | 零差异 |
| `cargo clippy -p nlos-system-control --features daemon --all-targets -- -D warnings` | 0 | 零警告 |
| `cargo test -p nlos-system-control --features daemon --test daemon_eight_channel_mount -- --test-threads=8` | 0 | `4 passed`（含已登记 child 只对该 child 可见，以及未登记 child 仍 `NOT_FOUND`） |
| `tsx tests/conformance/ipc/w82_r5_eight_channel_live.ts` | 0 | 见下方原文 |
| `.venv/bin/python tests/conformance/ipc/sabi_v1_1_python.py` | 0 | `ALL 7/7 SABI v1.1 CONFORMANCE CASES PASSED` |
| `.venv/bin/python -m pytest tests/conformance/ipc/dogfood_qq_agent_v1_1.py::test_qq_agent_v1_1_dual_process_dogfood_e2e -q --tb=short` | 0 | `1 passed`。断言 mint id 16 字节、read 5 字节、`released is True`、`query_remaining_api_calls == 10000`。dogfood 仍用假 host，不调用 `list_tools`、`llm_chat` 或 `attenuate_budget` |

本轮没有复跑 `tsx tests/conformance/ipc/sabi_v1_1_typescript.ts`。§6 的 `12/12` 不计入这次命令。

TypeScript live 原文：

```text
[w82-r5-ts-live] PASS offered=system_control,channel,wait_control,operation_control,service_directory,llm_gateway,tool_sandbox,blob_reference query_budget=ok attenuate=ok child_remaining=1 parent_remaining=10000 llm_chat="19:provider effect requires reconciliation" list_tools=ok:1 invoke_tool=not-run wrong_digest=ok mint=ok read=ok release=ok
```

方法矩阵（预置开关、`--llm-model-price local-qwen`、宿主登记 child、真实 wasm host）：

| 方法 | 结果 | 观察 |
|---|---|---|
| 八个 `negotiate`、`list_waits`、未知 operation `query` | 通过 | 冻结通道仍可调用；`list_waits` 为空；operation 为 `NOT_FOUND` |
| 无 signer 的 mint | 客户端拒绝 | `MISSING_COMMAND_PROOF` |
| 有证明但 `capability_handles` 为空的 mint | `RIGHTS` | `command proof source is not a resolved session capability` |
| 父 `query_budget` | 通过 | remaining `api_calls = 10000`；衰减之后 limit 与 remaining 仍是 `10000` |
| 错会话或空选择器的 `attenuate_budget` | `NOT_FOUND` | `not registered`；没有从线上选择器造 child |
| 匹配宿主登记 process 与 session 的 `attenuate_budget` | 通过 | `granted_limit.api_calls = 1` |
| 子会话 `query_budget` | 通过 | limit 与 remaining 的 `api_calls` 都是 `1` |
| `llm_chat` `local-qwen` | `EFFECT_UNKNOWN`（19） | `provider effect requires reconciliation`。输出里没有 `no supported price`，也没有 `no provisioned account`。价格与根账户已经通过；提供者调用留下未知效应。没有完成的聊天回复 |
| `list_tools` | 通过 | 恰好 1 个工具，名为 `echo` |
| `invoke_tool` | 未调用 | 没有可执行工具包，不把目录成功写成调用成功 |
| 错文件摘要 mint | `INVALID_ARGUMENT` | `differs from its mint-time commitment` |
| 正确摘要的 blob mint / read / release | 通过 | read 返回 5 字节 |

未跑：`nlos-system-control` lib、`nlos-driver-llm-http`、TypeScript `12/12` 复跑、`invoke_tool`、篡改 `command_proof`、schema/golden、`ROAD-E-001`、Linux/Windows、`NLOS_DOGFOOD_EXPECT_FULL`。`H8 = 0`。台账计数不改。

## 8. 闭合白名单与 fixture `invoke_tool`（同日，真实 socket）

§7 的 `EFFECT_UNKNOWN` 不是外部提供者半完成。`--enable-llm-gateway` 发现本机 `~/glm-keypool/config.json`。本地池在转发上游之前以 HTTP 400 拒绝 `local-qwen`（不在组白名单）。网关已先写 attempt fence，于是把这次已完成的拒绝记成 `provider effect requires reconciliation`。仓库没有宿主内合成聊天完成：`LlmGatewayMode::Embedded` 仍向 `127.0.0.1:9` 发 HTTP，生产 CLI 不选择它。本轮不伪造回复。

修复两处，都不放宽 1A/2A/3A/4：

1. 每个发现到的组（含默认组）都有非空 `allowModels` 时，价格表接受但白名单不包含的模型在 `Prepare` 之前返回 `NOT_SUPPORTED`（16）`provider does not offer this model`。不写 fence，也不发 TCP。直接环境端点的模型列表只是默认值，`model_allowlist_exhaustive = false`，不走这条拒绝。
2. 调度已经发出且上游返回完成的 HTTP 400/404/413/422 时，日志记 `Stop::Provider` 且歧义尝试数为 0。实时与同一幂等键重放都是 `provider call failed`，不是 `EffectUnknown`。fence 计数仍留在聊天记录上。5xx、超时和无法解析的 200 仍是 `EffectUnknown`。

`invoke_tool` 使用 §7 的目录 WAT，并按 `nlos-wasm-sandbox` 测试 guest 增加 `run`，向 stdout 写 JSON `42`。清单 epoch 改为 `3000` tick × `10` ms（30000 ms，不超过宿主 `MAX_WALL_MS`）。这是常量 JSON，不是把参数回声，也不是独立可执行 wasm 包。

本轮命令（`CARGO_TARGET_DIR` 为集成树 `target/`，TypeScript 用主检出 `node_modules/.bin/tsx`）：

| 命令 | 退出码 | 结果 |
|---|---:|---|
| `cargo test -p nlos-driver-llm-http --lib --test gateway --test keypool_and_budget_gate -- --test-threads=8` | 0 | lib `11 passed`；gateway `24 passed`；keypool `9 passed` |
| `cargo clippy -p nlos-driver-llm-http --all-targets -- -D warnings` | 0 | 零警告 |
| `cargo fmt --all -- --check` | 0 | 零差异 |
| `cargo test -p nlos-system-control --features daemon --test daemon_eight_channel_mount -- --test-threads=8` | 0 | `4 passed` |
| `tsx tests/conformance/ipc/w82_r5_eight_channel_live.ts` | 0 | 见下方原文 |

TypeScript live 原文：

```text
[w82-r5-ts-live] PASS offered=system_control,channel,wait_control,operation_control,service_directory,llm_gateway,tool_sandbox,blob_reference query_budget=ok attenuate=ok child_remaining=1 parent_remaining=10000 llm_chat="16:provider does not offer this model" list_tools=ok:1 invoke_tool=ok:42 wrong_digest=ok mint=ok read=ok release=ok
```

方法矩阵（预置开关、`--llm-model-price local-qwen`、宿主登记 child、真实 wasm host、闭合发现白名单）：

| 方法 | 结果 | 观察 |
|---|---|---|
| 八个 `negotiate`、`list_waits`、未知 operation `query` | 通过 | 与 §7 相同 |
| 无 signer 的 mint | 客户端拒绝 | `MISSING_COMMAND_PROOF` |
| 有证明但 `capability_handles` 为空的 mint | `RIGHTS` | `command proof source is not a resolved session capability` |
| 父 `query_budget` | 通过 | 衰减之后 limit 与 remaining 的 `api_calls` 仍是 `10000` |
| 错会话或空选择器的 `attenuate_budget` | `NOT_FOUND` | `not registered` |
| 匹配宿主登记的 `attenuate_budget` | 通过 | `granted_limit.api_calls = 1` |
| 子会话 `query_budget` | 通过 | limit 与 remaining 的 `api_calls` 都是 `1` |
| `llm_chat` `local-qwen` | `NOT_SUPPORTED`（16） | `provider does not offer this model`。价格与根账户已经通过。没有 `EFFECT_UNKNOWN`，也没有完成的外部聊天回复 |
| `list_tools` | 通过 | 恰好 1 个工具，名为 `echo` |
| `invoke_tool` `echo` | 通过 | `output_json` 为 `42` |
| 错文件摘要 mint | `INVALID_ARGUMENT` | `differs from its mint-time commitment` |
| 正确摘要的 blob mint / read / release | 通过 | read 返回 5 字节 |

未跑：`nlos-system-control` lib、TypeScript `12/12`、Python `7/7`、dogfood、篡改 `command_proof`、schema/golden、`ROAD-E-001`、Linux/Windows、`NLOS_DOGFOOD_EXPECT_FULL`、外部提供者上的完成聊天。`H8 = 0`。台账计数不改。单字节 `command_proof` 篡改与 Windows 清单路径由 §9 接上。

## 9. 篡改 command_proof 与 Windows 清单绝对路径（2026-11-30）

PR [#63](https://github.com/cty12356541/llmos/pull/63) 在尖 `37e9048269e5371f4058b1cfbad725e74ead03d1` 上，`windows-latest` 与 `daemon feature (windows-latest)` 都失败在 `tool_sandbox_control::tests::manifest_requires_absolute_artifact_and_nonzero_epoch`。样例路径 `/tmp/tool.wasm` 在 Windows 上不是绝对路径，解析器返回 `tool artifact path must be absolute`。macOS 与 Ubuntu 的对应检查是成功的。Scale probe 两条为 `skipped`。其余当时已完成的检查为成功。

修复只改测试样例：Unix 仍用 `/tmp/tool.wasm`，Windows 用 `C:\nlos\tool.wasm`，并断言解析结果 `is_absolute`。相对路径 `tool.wasm` 的拒绝不变。这不放宽运行时的绝对路径检查。

本轮命令（`CARGO_TARGET_DIR` 为集成树 `target/`，TypeScript 用主检出 `node_modules/.bin/tsx`，平台 macOS arm64，`rustc 1.99.0`）：

| 命令 | 退出码 | 结果 |
|---|---:|---|
| `cargo fmt -p nlos-system-control -- --check` | 0 | 零差异 |
| `cargo test -p nlos-system-control --features daemon --lib manifest_requires_absolute_artifact_and_nonzero_epoch -- --test-threads=8` | 0 | `1 passed`；`75 filtered out` |
| `cargo clippy -p nlos-system-control --features daemon --all-targets -- -D warnings` | 0 | 零警告 |
| `tsx tests/conformance/ipc/w82_r5_eight_channel_live.ts` | 0 | 见下方原文 |

TypeScript live 原文：

```text
[w82-r5-ts-live] PASS offered=system_control,channel,wait_control,operation_control,service_directory,llm_gateway,tool_sandbox,blob_reference query_budget=ok attenuate=ok child_remaining=1 parent_remaining=10000 llm_chat="16:provider does not offer this model" list_tools=ok:1 invoke_tool=ok:42 wrong_digest=ok tampered_proof=ok mint=ok read=ok release=ok
```

`tampered_proof` 使用同一 operator seed 的签名，只把 `command_proof.signature` 的首字节翻转后再 mint。服务返回 `DURABILITY`（12），`safe_message` 为 `Blob capability authority failed`。随后用未篡改证明的 mint/read/release 仍成功。这是线端单字节签名负例，不是 `path_handle`、`recipient_principal_id`、`max_reads` 或 scope 字段逐项篡改矩阵，也不是生产 `CapabilityAuthorizer`。

`llm_chat` 仍是 `NOT_SUPPORTED` / `provider does not offer this model`。没有完成的外部聊天回复。

未跑：TypeScript `12/12`、Python `7/7`、dogfood、schema/golden、`ROAD-E-001`、`NLOS_DOGFOOD_EXPECT_FULL`、外部提供者上的完成聊天，以及本提交之后的 Linux/Windows CI。`H8 = 0`。台账计数不改。
