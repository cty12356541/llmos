# llmos 深度评审｜从系统机制到可独立运行的应用

2026-12-13 · NLOS v0.5 · EVAL-20261213 / Attempt 1

主线 `ed4a12657b54b16db5bd7e53e35117e6c4556d02` · macOS arm64 · Rust 1.99.0

**建议继续投入通用 NLOS，暂缓阶段 E 退出和 SABI v1.0 长期冻结。** 最有价值的成果是多个尝试竞争完成同一任务时，系统能约束谁有权提交、何时必须停止重试。最需要回答的问题是，独立开发者写出的应用交给普通用户后，用户能否在日常操作中获得同样的保证。

按[总纲 §1、§28、§30](../../../design/06-架构设计总纲-v0.5.md)评判系统完整性。下文把本轮实测、源码检查、历史记录和建议分开。新增证据按单进程探针保守登记为 H3，历史等级各自适用。本文不改写架构决策、历史批准或发布状态。

## 01　哪些成果值得保留

**把模型的建议和系统的决定分开。** 即使模型提出了正确方案，两个执行者仍可能重复发送请求。更棘手的情形是请求已经送达，回复却随网络中断丢失。此时简单重试会让用户承担重复执行的后果。

在任务库中，[派发令牌](../../../../crates/nlos-task/src/effect.rs#L2026)与取消代际在同一事务中检查。结果未知时，[对账逻辑](../../../../crates/nlos-task/src/reconcile.rs#L3031)持久化隔离状态并冻结任务结果，[提交路径](../../../../crates/nlos-task/src/store.rs#L4633)阻止新赢家。仓内有[并发竞争](../../../../crates/nlos-task/tests/task_authority.rs#L938)和[重启对账](../../../../crates/nlos-task/tests/effect_reconcile.rs#L1581)测试。这些约束换模型、换界面、甚至完全不用模型时仍有价值。

**下一道难题是让系统知道外部究竟发生了什么。** [对账请求](../../../../crates/nlos-task/src/reconcile.rs#L80)仍由调用方提供证明摘要占位，[模型网关的这一入口](../../../../crates/nlos-driver-llm-http/src/gateway_wire.rs#L206)拒绝任务或预留绑定。现有证据支持任务库的唯一提交，尚不足以保证外部服务只执行或计费一次。建议在可核对的测试端点丢弃首次响应，重启后逐笔核对请求、账单与任务回执。拿不到端点证明时，应保持结果未知并向用户说明。

| 领域 | 站得住的证据 | 仍需验证 |
|---|---|---|
| 进程与数据 | 本轮复跑了[无模型子进程](../../../../crates/nlos-slice-k/tests/road_a003_pure_code_e2e.rs#L956)强杀、恢复、卸载后两版数据读回 | 干净主机上由独立应用走同一条路径 |
| 分布式 | [既有故障试验](../../stage-c/c-xhost-005-chaos-proxy-and-h6-multi-machine-gate.md)覆盖子进程、真实 TLS、断流与时钟偏差 | 真实断电、跨地域长期负载与设备失联后的物理清理 |
| 资源 | 预留和结算有账本，Wasm 客体有页数和执行量限制 | [宿主控制器提案](../../../management/adrs/0029-del-res-host-resource-controller-topology.md)仍待落地，原生进程 CPU、内存和 I/O 硬限需分平台实测 |
| 本地通信 | 本轮五服务会话测试 17/17 通过，含单连接千轮请求与派发前取消 | 用户从不同入口操作同一个任务后，结果和回执能否一致 |

## 02　两个节点就能发现的容量问题

**本轮实测。** [驱动配置](../../../../crates/nlos-system-control/src/materialization_driver.rs#L77)将物化窗口定义为全局上限。物化指节点获准从计划进入准备执行的阶段。使用同一驱动、两个已就绪且互无依赖的节点、默认任务准入和独立 SQLite 数据库，只观察首周期。

| 计划分布 | 全局窗口 | 批准数 | 实际占用 | 判断 |
|---|---:|---:|---:|---|
| 一个计划，两个节点 | 1 | 1 | 1 | 符合 |
| 两个计划，各一个节点 | 1 | 2 | 2 | **超过上限** |
| 两个计划，各一个节点 | 2 | 2 | 2 | 符合 |

反例中两条持久记录都从 `Eligible` 变为 `Materializing`。这排除了只读统计显示错误的解释。试验只验证物化席位，未观察实际进程数、模型请求或费用超额。

[驱动循环](../../../../crates/nlos-system-control/src/materialization_driver.rs#L416)依次处理计划，[选择器](../../../../crates/nlos-plan/src/scheduler.rs#L423)却只减去当前计划占用的席位。[循环末尾的求和](../../../../crates/nlos-system-control/src/materialization_driver.rs#L451)发生在批准之后。若应用仅靠拆分计划就能多拿名额，压力控制和不同应用间的公平性都难以预测。

另一处差距在性能口径。[单机 10 万逻辑节点的历史对照](../../stage-c/c-sched-002-indexed-select-scale-20261122.md#L80)中，优化选择器每次选 68 项，单线程中位延迟为 163–481 微秒。常驻驱动在选取和有产出后的复查仍调用旧的 `select()`。新算法省去部分跳过原因的枚举，不能直接把基准提速计入整机吞吐。

**建议先保正确性，再接快路径。** 在同一准入域核算已有占用和新增席位，恢复中的在途请求沿用原席位。增加多计划、反转遍历顺序、重启和缩窗测试，再测首个任务等待时间、取消延迟和完整周期的 p95。单纯切换查询函数不能修复共享额度问题。

## 03　为什么现有兼容门还不足以支持长期冻结

[ADR-0027 §2.4](../../../management/adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md#L151)要求参考应用只依赖公开 SDK 等接口，点名禁止通过本地路径依赖 `nlos-task`。本轮在同一提交上核对了三件事。

1. [巡检应用](../../../../examples/ecosystem-apps/field-survey-app/Cargo.toml#L22)和[知识观测应用](../../../../examples/ecosystem-apps/knowledge-observatory-app/Cargo.toml#L22)都直接引用该库。[先前的样板报告](../e-market-001-reference-apps-and-drivers.md#L28)把它归入公共库，与已采纳决策冲突。
2. [Python 审计](../../../../scripts/run_road_e001_upgrade_matrix.py#L158)和 [Rust 门禁](../../../../tests/stage_e_road_e001_upgrade_gate/tests/road_e001_zero_recompile_upgrade_gate.rs#L200)仅对驱动检查这条禁令。现有审计报告零违规。按 ADR 判断，两个应用均不满足独立构建要求。
3. 本轮采集 16 份文件快照，[校验器](../../../../scripts/run_road_e001_upgrade_matrix.py#L255)确认其中 8 个包的 SHA-256 和大小与冻结常量及清单一致。[封装脚本](../../../../examples/ecosystem-apps/seal-n1-baseline.sh#L66)打包预置目录。[升级测试](../../../../tests/stage_e_road_e001_upgrade_gate/src/step_d_n_recovery_and_lifecycle.rs#L874)读取两个入口时，[载荷执行函数](../../../../crates/nlos-slice-k/src/payload.rs#L17)用字节摘要驱动模拟提供方并写入真实回执。该步骤没有运行包内应用程序，也不能从构建清单反推封存载荷链接了内部库。

[历史升级矩阵](../e-road-001-zero-recompile-host-upgrade-gate.md)仍能支持受测封存字节、状态迁移与协议兼容结论。本轮将“应用仅依赖公开 SDK”判为**不满足**，将“旧版独立应用在新宿主继续执行原有业务”列为**未证实**。这两项分别需要依赖图检查和真实执行验收。

## 04　用户按下确认后发生什么

**源码检查，未启动图形界面。** [历史本地模型试验](../e-trial-001-llm-http-driver.md#L118)已有真实回复和意图解析记录。本次沿桌面命令面板追踪到三个边界。

- [提交面板](../../../../desktop/src/views/omnibar/palette-view.ts#L1050)关闭后交给[主程序回调](../../../../desktop/src/main.ts#L1952)。回调只处理需要安全确认的提案，没有处理直接后台任务。确认分支生成[界面内的决定回执](../../../../desktop/src/trusted-ui/z4-security-dialog.ts#L1087)，未见在该分支用回执向守护进程创建任务。
- [确认请求](../../../../desktop/src/main.ts#L1955)给发布者和验签标志填入固定值，缺少应用身份时填入默认 ID。用户需要看到可从实际安装记录核对的身份。此处是信息来源问题，本轮没有观察到越权执行。
- [桌面验收](../../../../desktop/src-tauri/tests/d_road_001_non_dev_multi_app_e2e.rs#L610)在批准后结束一个测试，下个测试从预置通知状态开始。两者各自有价值，仍缺同一任务从提交到产出的连续证据。

同样的区别也见于取消操作。[OperationControl](../../../../crates/nlos-system-control/tests/daemon_session_mux.rs#L1462)可以取消尚未派发的操作并返回无副作用回执。[SystemControl 的对应执行器](../../../../crates/nlos-system-control/src/daemon.rs#L1114)对暂停、恢复和取消明确返回未接通。展示可操作按钮前应查询实际支持范围。

## 05　下一次验收应该交给谁

按[总交付计划](../../../management/nlos-goal-delivery-plan.md#L198)，建议以一项外部应用任务串起交付。开发者自行选择应用，维护者只提供安装包、公开 SDK 和文档。以下用“离线整理巡检记录，联网后同步一次”说明验收方式，实际题目由开发者决定。

| 顺序 | 责任与试验 | 通过条件 |
|---|---|---|
| 1 | 调度与兼容维护者修复两处反例 | 拆分计划不增加准入数。应用和驱动都拒绝禁用依赖，现有封存包仍可核验 |
| 2 | 外部开发者只拿发行制品构建应用 | 不挂载本仓源码，不改内核。无模型时仍能处理本地数据，输出由实际程序产生 |
| 3 | 非开发者通过桌面授权、暂停、恢复并重新打开结果 | 同一任务 ID 串起界面、守护进程、文件摘要和回执。拒绝授权时没有写入 |
| 4 | 第二位维护者处理断网、丢回复、升级和回滚 | 未知结果不重复派发，旧应用无需重新构建，用户数据可恢复，外部次数和账单能核对 |

**工程组织上的选择。** [风险台账](../../../management/risks.yaml)仍把单人维护列为开放风险。让第二位维护者只凭发行材料完成一次故障恢复，比继续增加同一控制域内的评审数量更能检验交接能力。建议等上述任务揭示真实接口缺口后，再决定是否扩充 SDK 语言或更大规模基准。

## 06　版本与证据口径

- **主线。** 评审时核对了远端 `main` 与本地提交一致。[守护进程服务目录](../../../../crates/nlos-system-control/src/directory_control.rs#L69)提供五项服务。A–D 按历史边界退出，E0–E7 按 W81 记录完成工程交付。阶段 E 未正式退出，长期兼容承诺待维护者裁定。
- **集成分支。** 远端 `feat/w82-wave5-eight-channel-mount` 位于 `390064145`，比评审主线多 13 个提交。[该版本的实测记录](https://github.com/cty12356541/llmos/blob/39006414537c0080a7262f68aee1404928832e43/docs/evidence/stage-e/w82-r5-eight-channel-mount-20261130.md)已覆盖八服务协商、子预算、工具样例与 Blob 读写，末次探针的模型请求返回 `NOT_SUPPORTED`。这条路径仍缺完成的外部回复。该记录仅用于比较，未合入受评主线。
- **统计。** 在收录本报告前，[台账](../../../management/claims.yaml)有 169 条声明、224 份证据、17 项风险。153 条声明部分通过，6 条完成，9 条进行中，1 条尚未开始。B–E 登记的 10 项 ROAD 门均为部分通过，生产现场 H8 为零。工作包和能力声明口径不同，不能据此推算项目完成率。
- **校验的局限。** [台账规则](../../../management/ledger-schema.md#L63)检查路径、枚举、索引及所引证据最高等级。它无法判断测试是否执行了声明所指的程序。建议每个跨层验收同时保存一个应被拒绝的负例及一条贯通的任务轨迹。

## 附录　复核方法

所有命令在受评主线仓库根目录执行。未运行全仓测试、全量升级矩阵、图形桌面、真实外部模型、跨机硬件或长期用户试点。

### 本机回归

```sh
python3 -B scripts/lint_claims.py
python3 -B tools/verify_stage_e_ledger_coverage.py --mode strict
python3 -B tools/check_golden_immutability.py
python3 -B -m unittest scripts.test_lint_claims
cargo +stable test --offline --locked -p nlos-system-control --features daemon --test daemon_session_mux
cargo +stable test --offline --locked -p nlos-slice-k --test road_a003_pure_code_e2e
env -u NO_PROXY cargo +stable test --offline --locked -p nlos-slice-k --test road_a003_pure_code_e2e
```

四项 Python 命令均退出 0，单测 44 项通过。会话测试首次因本机沙箱限制 Unix 套接字退出 101，获准使用本地套接字后 17 项通过，退出 0。

纯代码用例首次 1 过、1 败、1 忽略，退出 101。强杀恢复通过。[负例夹具](../../../../crates/nlos-slice-k/tests/road_a003_pure_code_e2e.rs#L1543)给中间进程注入 9 个变量，同时继承已有的 `NO_PROXY`，观测到 10 项。只在该命令移除此变量后 2 过、1 忽略，退出 0。被忽略的是由父测试单独拉起的子进程入口。未据此认定孙进程环境泄漏。

### 样板依赖与封存

```sh
python3 -B - <<'PY'
from pathlib import Path
import scripts.run_road_e001_upgrade_matrix as m
root = Path.cwd()
print(m.audit_workspace_ecosystem_manifests(root))
for path in sorted(Path("examples/ecosystem-apps").glob("*/Cargo.toml")):
    for line_no, line in enumerate(path.read_text().splitlines(), 1):
        if line.startswith("nlos-task"):
            print(f"{path}:{line_no} {line}")
snapshot = m.capture_sealed_snapshot(root)
print(len(snapshot), m.verify_seals_against_snapshot(root, snapshot))
PY
```

```text
[]
examples/ecosystem-apps/field-survey-app/Cargo.toml:22 nlos-task = { path = "../../../crates/nlos-task" }
examples/ecosystem-apps/knowledge-observatory-app/Cargo.toml:22 nlos-task = { path = "../../../crates/nlos-task" }
16 []
```

退出 0。第一行是现有检查器的违规列表，最后一行是快照文件数和 8 个包的校验差异列表。

### 物化窗口反例

[独立探针源文件](./nlos-evaluation-20261213-artifacts/window.rs)使用固定时钟和固定节点输入，不依赖外部服务。在仅含受评提交的工作树中，需先从本报告复制探针到相同的附件路径。复现需有受评版本依赖缓存，本机 `+stable` 与仓库锁定的 1.99.0 一致。命令在临时目录生成清单和数据库，不写项目源码。

```sh
(
  set -e
  d=$(mktemp -d)
  mkdir "$d/src"
  cp Cargo.lock "$d/"
  cp docs/evidence/stage-e/reviews/nlos-evaluation-20261213-artifacts/window.rs "$d/src/main.rs"
  {
    printf '%s\n' '[package]' 'name="eval-window"' 'version="0.1.0"' 'edition="2024"' '[dependencies]'
    for lib in clock plan task types; do
      printf 'nlos-%s={path="%s/crates/nlos-%s"}\n' "$lib" "$PWD" "$lib"
    done
    printf 'nlos-system-control={path="%s/crates/nlos-system-control",features=["daemon"]}\n' "$PWD"
  } > "$d/Cargo.toml"
  CARGO_TARGET_DIR="$PWD/target" cargo +stable run --quiet --offline --manifest-path "$d/Cargo.toml"
)
```

```text
control plans=1 nodes_each=2 cycles=1 window=1 seats_in_use=1 total_approved=1 before=[Eligible, Eligible] after=[Eligible, Materializing]
two-plans plans=2 nodes_each=1 cycles=1 window=1 seats_in_use=2 total_approved=2 before=[Eligible, Eligible] after=[Materializing, Materializing]
control-wide plans=2 nodes_each=1 cycles=1 window=2 seats_in_use=2 total_approved=2 before=[Eligible, Eligible] after=[Materializing, Materializing]
```

两次独立复跑均在最后的共享席位断言失败，实得 2、期望 1，退出 101。修复后应验证三组批准数依次为 1、1、2，并检查探针退出 0。
