# 控制命令回执的归属与断线恢复

2026-12-13 · `DEL-CTRL-REPLAY` / `DEL-UX-RECONCILE-FAULT` · 集成基线 `67733e54c` · macOS arm64 · H4

**客户端未读回执就断开时，原用户能重连同一守护进程，凭原命令号查到回执。** 其他用户不能借用该编号取走结果或重新执行命令。范围限于已挂载同一份记录的控制服务。[规范 §25.3](../../design/06-架构设计总纲-v0.5.md)与[上一轮四入口测试](./d-ipc-001-twelve-domain-enum-and-symmetry.md)是本次核对基线。

## 01　服务端先确认谁在请求

旧路径按编号找结果，缺少对请求者和完整命令的核对。重用编号时，改变动作、对象或版本可能得到上一次的成功，已保存结果也可能被覆盖。首轮回归出现三个失败。

[服务处理器](../../../crates/nlos-system-control/src/lib.rs)每次先授权，再由[命令记录](../../../crates/nlos-system-control/src/desktop_enum/command_status.rs)保留本次执行位置。认证连接取握手验明的控制域与主体，并比对 SABI 调用方。普通本地请求没有该认证身份。单次请求与长连接使用相同规则。握手证明连接身份，没有给每条命令增加签名。

| 已有记录与新请求 | 行为 |
|---|---|
| 同一请求者、同号、同内容 | 已完成则返回原回执。执行中可查到 `UNCERTAIN`，并发提交不会再次进入执行器 |
| 动作、范围、对象、期望版本、理由、输入摘要或执行绑定发生变化 | 返回 `CONFLICT` 和 `DO_NOT_RETRY`，保留原结果 |
| 调用身份不符 | 拒绝提交和查询，返回 `RIGHTS` 和 `DO_NOT_RETRY` |
| 明确拒绝或结果未知 | 记录失败指令。仅明确指示可以原键重试的失败才准许再次占位。未知结果不能据此换号重送 |
| 明细已淘汰 | 查询不再有明细。原号仍受限制，不能重新执行。查无记录不能证明从未执行 |

按完成顺序淘汰，最多保留 512 条明细，包含执行中记录。全部在途时拒绝新增并返回 `QUOTA`。每个淘汰编号仍占 16 字节及集合开销，总量随进程使用增长。重启后这些记录一并丢失。生产准入前还需验证持久化、回收策略及跨进程恢复。未接入共享记录的执行器自负重放语义。只有诊断结果、没有归属证明的来源不能向 SABI 返回回执。

## 02　三个可复跑的检查

| 检查 | 本地结果与边界 |
|---|---|
| [控制处理器](../../../crates/nlos-system-control/tests/command_reconciliation.rs) | 5 项通过。覆盖并发占位、相同调用方改变内容、执行器重建、容量淘汰、可重试与终局失败、无归属记录和记录来源冲突 |
| [真实连接](../../../crates/nlos-system-control/tests/daemon_session_mux.rs) | 18 项通过。新增 `authenticated_command_reconciliation_owns_status_across_connections` 发送工作区设置写入，测试端等服务端记录完成后关闭未读的本地客户端。先重连只查一次，再独立检查其他身份及普通连接被拒、同号变参冲突、两次显式同号重放的响应一致 |
| [四入口](../../../desktop/src-tauri/tests/ipc_enum_symmetry_side.rs) | 5 项通过。将每条入口置于独立但相同的初始状态，逐字节比对受测回执。另在同一份记录上双向检查 GUI 认证身份和本地调用方互查被拒，随后核对原回执不变 |

原四入口测试有两项依赖不同身份共用已执行记录，修复归属后先失败。现有对照中 GUI 走认证 IPC，自然语言和 CLI 走普通测试端点，结构化 API 进程内调用。四入口同结果不表示四种传输都经认证，也不证明四条请求的字节一致。断开实验验证的是客户端未读回复时的恢复，不涵盖服务器崩溃、磁盘断电或跨守护进程恢复。

```sh
cargo test --locked -p nlos-system-control --features daemon \
  --test command_reconciliation --test daemon_session_mux
cargo build --locked -p nlos-system-control --features daemon --bin system-control-cli
LLMOS_SYSTEM_CONTROL_CLI="$PWD/target/debug/system-control-cli" \
  cargo test --locked --manifest-path desktop/src-tauri/Cargo.toml \
  --features dev-fixture --test ipc_enum_symmetry_side
```

以上为默认构建目录的 Unix 命令。控制服务、IPC 和四入口测试的 Clippy 警告检查通过。协议及黄金向量保持原样。判断新任务是否创建仍须看[桌面命令面板的实测范围](./d-omnibar-002-desktop-preview-20261213.md)。

## 03　同一目标可以有多次独立操作

`DEL-CTRL-NL` · 基线 `eba1bdcf9` · 2026-12-13

旧解析入口在部分写请求中把目标号当作命令号。同一组先暂停再恢复，第二次会与第一条记录冲突。保留旧入口的兼容行为，增加[带独立编号的受控编译入口](../../../crates/nlos-system-control/src/nl.rs) `parse_nl_command_with_id`。宿主为每次新动作预分配 16 字节编号，并保留原号供查证。该参数不给调用者增加权限，读取请求的目标也不改变。

- [同一份记录上的操作序列](../../../crates/nlos-system-control/tests/nl_command_identity.rs)在原入口下 2 项失败、1 项通过。新入口 3 项通过，版本依次为 2 → 3 → 4 → 4。更改动作却重用原号会冲突，正确的恢复命令使用新号，显式回放不再推进版本。中英文查询均可取回原结果。23 组写入句型逐字段比对。
- [四入口](../../../desktop/src-tauri/tests/ipc_enum_symmetry_side.rs)把暂停、迁移的命令号与对象号分开，固定相同的理由和版本。自然语言、GUI 和结构化 API 在提交前对比类型化命令，CLI 子进程传入同一组参数。四路回执逐字节相同，迁移状态还必须为已完成，并带正确对象与原回执。仅比较四份相同的错误不算成功。
- 定向控制套件 95 项通过，另有 1 个默认忽略的性能探针。无默认特性下独立测试 3 项通过，四入口文件 5 项通过。复跑上节桌面命令及下列两条命令。新入口未接入桌面自由文本任务创建。

```sh
cargo test --locked -p nlos-system-control --features daemon --lib \
  --test nl_command_identity --test command_reconciliation \
  --test control_command_cli --test triple_path_receipt_parity
cargo test --locked -p nlos-system-control --no-default-features --test nl_command_identity
```
