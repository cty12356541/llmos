# 通往通用现代 NLOS 的总交付任务计划书

> **长期目标是 Windows/macOS 级通用现代 NLOS。** 先让开发者只拿安装包、公开 SDK 和文档就能交付应用，让普通用户在断网、重启和宿主升级后继续同一件工作。
>
> [首个双周](#首个双周) · [90 天验收](#前-90-天的三次验收) · [交付依赖](#3-近端依赖图与并行屏障) · [验收与复盘](#滚动决策与交接)

2026-12-13 · `PLAN-20261213 / Attempt 1` · 规划基线 `ac3012de2` · 维护者负责范围与发行决策。本文是唯一总交付路线。既有执行状态为 `IN_PROGRESS`，本次新增排序和时间窗为 `PROPOSED`，不改变已批准的工作或已有签字。

## 24 个月滚动安排

**先用一件能重复完成的工作检验系统。** 内部先做工业项目知识应用。用户导入脱敏巡检记录和图片，离线生成可编辑报告，联网后授权同步，关机再打开仍能追溯每次修订。外部开发者另行选题，以检验系统能否承载设计者未预见的应用。

`T0` 取首轮实际开工日。按一名维护者、小批量并行实现和独立复核估算。前 90 天排到任务，其后按评审窗口安排。每行以最后一列决定能否扩大范围，日期只触发复盘。

| 复盘窗口 | 牵头人和主要交付 | 验收时要看到的结果 |
|---|---|---|
| 第 1–30 天 | 调度、兼容负责人修复两处反例，集成人核验 W82 候选 | 拆分计划不能多拿席位。应用和驱动都能拦住禁用依赖。合并树留下可复验的服务清单和未决项 |
| 第 31–90 天 | 发行和桌面负责人交付首个内部可安装版本 | 在无源码树机器上实际生成报告，拒绝授权零业务写入。重开找回原任务，丢回复能核账或明确显示未知 |
| 第 4–6 个月 | 独立开发者试作，兼容负责人复验升级 | 仅凭候选包完成自选业务。冻结旧应用，原地升级宿主后再执行，核对输出与用户数据。第二位维护者按手册回滚 |
| 第 7–12 个月 | 平台、发行负责人交付可维护版本 | 三平台逐项验安装、签名、更新与恢复。受测语言有真实消费者和发布回执。非开发者完成跨应用任务，平台限制在授权前可见 |
| 第 13–18 个月 | 试点负责人和独立团队分别验证运维与生态 | 真实多用户完成日常任务和故障演练。第三方用正式制品复现升级，登记需要内核介入的缺口。两项可按各自前提提前启动 |
| 第 19–24 个月 | 独立评审人和维护者审查可持续性 | 第二位维护者独立完成恢复和发版演练。核对新增能力来源、旧应用升级后的可用性、现场损失与未覆盖范围，逐项决定支持、限用或延期 |
| 24 个月后 | 数据、设备、分布式和生态负责人按季接续 | 用多设备离线冲突恢复、真实设备失联清理、跨组织授权撤回等新场景复验，按 §6 重审兼容与支持成本 |

**首轮取舍。** 优先试用已有本地证据的 macOS arm64 和 Python SDK。第一周核实干净安装、公开调用与执行入口的缺口，第 30 天按实测结果确定组合。Rust 参考包的独立性单独验证。保留 Windows、Linux 回归。等有真实需求、维护人及测试资源，再安排新增 SDK 语言、公网商店和百万节点扩容。

**依据**　[v0.5 §1、§27–§30](../design/06-架构设计总纲-v0.5.md) · [主线评审与复现](../evidence/stage-e/reviews/nlos-evaluation-20261213.md) · [阶段 E 进度](./stage-e-progress.md#2026-12-13-主线证据复核) · [W82-B 设计](./w82-b-design-draft.md) · [SDK 等级](./language-sdk-support-plan.md#2-支持一种语言的等级)

## 1. 事实起点、权威归属与范围

**以原反例为回归输入。** 受评版本的两个计划在全局窗口为 1 时各拿一个席位。两个应用和一个驱动直接引用内部库，原门禁报告通过。[依赖审计与树外构建](../evidence/stage-e/e-eco-002-isolated-builds-20261213.md)已修复并复验。阶段 E 门禁 1 仍须证明旧应用在新宿主上能执行原业务。

<details>
<summary>既有工程与签认记录，按各自版本追溯。当前派发以本轮复核和 §5 为准</summary>

- A–D 在各自验收边界内已 `EXITED`；E0–E7 为 8/8 工程完成，阶段 E 仍待维护者签字，不能代签 `EXITED` 或 SABI v1.0 长期冻结。
- W82 的 A 会话与 B1–B4 库级服务已完成三平台验收；`W82-C` 与 `W82-D` 已完成 macOS 本地验收（[W82-C](../evidence/stage-e/w82-c-acceptance-20261121.md)、[Python SDK](../evidence/stage-e/w82-d-py-sdk-20261121.md)、[TypeScript SDK](../evidence/stage-e/w82-d-ts-sdk-20261121.md)，三平台 CI 待补跑）；`W82-INT` 维持 `IN_PROGRESS / PARTIAL`（已完成 `nlos-compat-shim` 三保留名映射、Daemon 吊销联动进程树回收、14 处勘误清零，并在 `W82-R3` 完成 `GAP-2 Part A` 网关信封对齐修复 [W82-R3-GW-FIX](../evidence/stage-e/w82-r3-gateway-envelope-fix-20261121.md) 与起草 [ADR-0028](./adrs/0028-w82-int-service-authorization-and-wire-binding.md) `PROPOSED`，**待人类维护者批复 `1A/2A/3A/4` 以解锁 `W82-R4` `GAP-1/2B/3` 与全 8 通道 Daemon 实时挂载**；另 `DEL-BASE` 表 3A 首轮校准与 `DEL-RES` 12 维画像已入账，见 [W82-INT 预检与签认清册](../evidence/stage-e/w82-int-precheck-20261121.md)、[DEL-RES 资源边界画像](./del-res-resource-profile.md)）；`W82-R4-IND`（2026-11-22，`DEL-BASE` 后不阻塞于 `ADR-0028` 的 4 路独立工程加固波）已在单机 macOS 完成本地实测（[B-RUNTIME-U11](../evidence/stage-b/b-runtime-u11-o1-purge-and-wake-storm-20261122.md) `H4`、`nlos-runtime-tokio` `181 passed` & `100K` 唤醒风暴 `wake_settle=85.97ms`；[C-SCHED-002](../evidence/stage-c/c-sched-002-indexed-select-scale-20261122.md) `H4`、`nlos-plan` `select_bounded` `100K` 提速 `216x-750x`；[D-NOTIFY-ATTN-001](../evidence/stage-d/d-notify-attention-policy-20261122.md) `H4`、`nlos-notify` `42 passed`；[E-ECO-001](../evidence/stage-e/e-eco-001-road-a003-pure-code-no-model-20261122.md) `H4`、`nlos-slice-k` `ROAD-A-003` 无模型纯代码闭环 `129 passed`），台账同步至 `224` 份证据（`H8 = 0`、三平台 CI 与桌面/外部生态门仍保留）。
- 历史基线 `a3a1c007` 的 push CI 常规 9 作业成功，2 个规模作业跳过，Pages 部署成功。`d2a32de9` 的原 Worker E2E 失败已诊断并在首波集成代码的 `include-ignored` 作业复验通过，原负面证据保留。[历史 push CI](https://github.com/cty12356541/llmos/actions/runs/43571919333) · [历史 Pages](https://github.com/cty12356541/llmos/actions/runs/43571919328) · [C 诊断 Evidence](../evidence/stage-e/w82-c-diag-20261116.md)

</details>

- 阶段 E 仍为 `IN_PROGRESS`，H8 为零。W81 与 [W82 首波](./stage-e-progress.md#2026-11-16-首波执行)保留历史范围。[评审 §06](../evidence/stage-e/reviews/nlos-evaluation-20261213.md)记录了分支差异。[本轮复验](../evidence/stage-e/reviews/w82-r5-20261213.md)已核实候选的四项决定，后续沿用。
- 本文安排交付顺序、工作包与验收。`DEL-*` 承接 B/C/D/E，不增设阶段或需求。进度归各阶段进度单，规范归 v0.5，决策归 ADR，事实归提交与证据，风险和声明分别归 `risks.yaml` 和 `claims.yaml`。裸机运行不构成前置条件。

## 2. 全局约束、派发和准出规则

1. 所有副作用共用 typed Intent/Action、Capability、Resource、Receipt；NL/GUI/CLI/API 无特权捷径。不能阻止旁路的部署按 `COOPERATIVE` 声明，不能宣称 strict。
2. 现有 v1.0 九通道与黄金语料零破坏；W82 三新通道保持已裁定的 64 KiB 编码载荷界、contract epoch 1、增量兼容与独立身份语义。设计冲突先形成裁定，不靠修改测试绕过。
3. 一个派发 = Task ID + 独立 Attempt + base HEAD + read-set + write-set + 验收与 Evidence 路径。以下 `R/W` 是允许范围，启动时收窄到实际文件清单；代码与对应测试归同一 owner。
4. 按[并行与提交协议](./project-knowledge-progressive-disclosure.md#61-子-agent-编排与依赖感知并行)及当前 AGENTS 选型。下文 Sol、Astra 表示职责偏好，派发前核对最新可用版本，显式设定模型和推理强度。高风险实现与复核分人承担，人类签认、账号和现场使用均由真实责任人负责。
5. `READY` 必须同时满足：依赖验收完成、契约无未决冲突、写集独占、工具/宿主可用、owner 接单。本文编制时所有包初始均为 `PROPOSED`；当前派发与验收状态见阶段进度单，“首批可派发”只表示条件齐备后可进入 READY。
6. 常规实现按“失败测试/复现 → 最小修改 → 目标验证 → 独立审查 → 集成复验”推进；只读复验不要求制造失败测试。每包独立提交，显式暂存写集；禁止顺带清理共享脏工作区。
7. 每个包输出 `docs/evidence/<所属既有阶段>/` 下的具名记录，含 SHA、环境、命令、原始输出/摘要、负例、范围和限制；管理计划本身不入 Evidence 索引。证据编号由 INT 查重后分配。
8. `VERIFIED` 需本包正向/失败/安全门及独立审查通过；`DONE` 另需最终树复验、入口/阶段进度/台账更新和提交回执。push、CI、发布、现场验证分别记录，不互相推断。

## 3. 近端依赖图与并行屏障

```mermaid
flowchart TD
  DEP[应用与驱动拒绝测试] --> ISO[修复后树外构建]
  KIT[内部宿主与公开 SDK 候选] --> ISO
  KIT --> RUN[实装应用与离线数据]
  RUN --> LOCAL[桌面本地控制]
  WIN[跨计划窗口] --> LOCAL
  R5[核验 R5 签认与对应挂载] --> FX[外部对账]
  FX --> SYNC[授权同步]
  LOCAL --> SYNC
  R5 --> INT[W82-INT 正式验收]
  KIT --> APP[独立试作与升级]
  INT --> DIST[正式宿主]
  SYNC --> DIST
  INT --> SDK[正式 SDK]
  APP --> SDK
  WIN --> PERF[驱动实测]
  PERF --> CAP[对应平台容量验收]
  RES[ADR-0029 与宿主资源实测] --> CAP
  CAP --> FIELD[现场试点]
  DIST --> FIELD
  SDK --> FIELD
  ISO --> ECO[独立生态复验]
  DIST --> ECO
  SDK --> ECO
  FIELD --> FINAL[DEL-ACCEPT]
  ECO --> FINAL
```

- W82 沿用 `B82-SDK = A + B` 和 `B82-INT = C + D`。R5 可先比较差异，正式验收仍须三平台、吊销联动和真实消费者。既有服务契约、库前置和 Windows 规模探针见 §4。
- 各包先按 DEL-BASE 核对拟支持范围。安装准备、只读追踪和本地受控试验可独立推进。对外发行按 DEL-EXT 补齐签名、账号和授权，外部资源缺失只阻塞受影响的结论。
- 共享协议、生成物、依赖清单与锁、守护进程入口、桌面可信确认入口和治理台账逐个指定唯一集成人。先固定版本与写集，独立车道并行。合流时检查差异、独立审查并复验，失败只阻塞依赖该结果的车道。
- 图中只列主要依赖。桌面和独立应用先使用内部候选。正式交付须通过 §4、§5 对应门槛，发布后再用公开制品复跑。实际派发以任务台账为准。

## 4. W82 可派发工作包

### W82-A-VERIFY：已合并会话与五通道验收

**Owner**：IPC 验证 Sol；独立边界审查 Astra。**blocked-by**：读取最新合并基线；**blocks**：B82-SDK、INT daemon 写入。
**R/W**：R=`nlos-ipc`、`nlos-system-control` 及 PR #43；W=这两 crate 的 A 原有测试/实现子集与本包 Evidence。输入为已合并实现，输出为复验回执；无反例则不改代码。
- [x] Windows 候选验证明文/认证各单连接 1,000 轮、独立同连接五通道混合分派与 clock 写事务计数，覆盖空闲关闭、断连、半帧、超限/畸形拒帧、60s 窗口老化、窗口内第 9 次断连、身份与连接隔离。测试列表、计数和断言范围见 [A 复验 Evidence](../evidence/stage-e/w82-a-verify-20261116.md)。
- [x] Windows 候选执行 `cargo test -p nlos-ipc --test session_mux` 与 `cargo test -p nlos-system-control --features daemon --test daemon_session_mux`；真实 Named Pipe 用例分别为 2 项与 12 项。
- [x] 集成代码 `4fc70be1` 在三平台完成 IPC 12/12、daemon 17/17 与拒帧老化，含真实 Unix socket / Named Pipe。主树定向验证和独立审查通过，A 验收完成。B 汇总通过后已开放 B82-SDK。[集成验收](../evidence/stage-e/w82-a-verify-20261116.md#2026-11-16-集成代码三平台验收)

### W82-C-DIAG：定时失败根因与受管 Worker 回收

**Owner**：诊断 Astra、定界后修复/验证 Sol。**blocked-by**：旧失败日志与对应 SHA；**blocks**：B82-INT（不阻塞 B2/B3/B4）。
**R/W**：R=`crates/nlos-up/tests/workers_e2e.rs`、定时 workflow、C 已合并代码；W=`crates/nlos-up/**`、`crates/nlos-package/**`、`crates/nlos-process/**` 中具名最小修复集与 Evidence；workflow 改动先交 integrator。
- [x] 保存 43530982662 原日志，定位通用 READY 前缀允许在 brain 启动前返回的竞态；等待带 Worker 数量的完整行，保留确定性红绿结果。诊断、验收及环境差异见 [C 诊断 Evidence](../evidence/stage-e/w82-c-diag-20261116.md)。
- [x] Ubuntu 22.04 局部执行 `cargo test --locked -p nlos-up --test workers_e2e -- --nocapture`；Windows 执行 `cargo test -p nlos-process --test platform_kill`，见真实父子树与兄弟不误杀用例。
- [x] 清单启动 adapter/brain、最小环境、根 ID 格式及真实权威绑定、父退出后重启、安全回收已在 macOS 本机验收；[W82-INT](../evidence/stage-e/w82-int-precheck-20261121.md) 已落地 Daemon 令牌吊销联动进程树回收，三平台 CI 复跑与跨权限/breakaway 残域继续按 U-2 保留。[C 验收 Evidence](../evidence/stage-e/w82-c-acceptance-20261121.md)
- [x] 集成代码 `4fc70be1` 在 Ubuntu 26.04.1 的 `cargo test --workspace --no-fail-fast -- --include-ignored` 作业成功。原失败项 `workers_launch_env_whitelist_and_sigterm_reclaims_tree` 实测通过，关闭原定时失败的 C-DIAG 子门。[复验记录](../evidence/stage-e/w82-c-diag-20261116.md#2026-11-16-集成代码的-ubuntu-worker-复验)

### CI-WINDOWS-SCALE-BARRIER：Windows Regime B 规模探针准备屏障

**Owner**：规模探针实现与验证 Sol，关键计时审查 Astra。**blocked-by**：Windows 定时失败原始日志与分诊；与 C 的 Unix Worker 诊断分别验收。
- [x] 分诊发现旧 Windows 三轮均未过 Regime B 的 2→8 分片吞吐门。隔离回归在最后一笔预置 Group 事务前暂停分片时，父已可见 ready。该缺口对原吞吐失败的实际影响尚未证实。[原 Windows 作业](https://github.com/cty12356541/llmos/actions/runs/43649840304/job/132615620831)
- [x] 将各分片 ready 移到所有预置事务之后，并在分片早退时终止和回收仍等待 go 的同伴进程。独立复核通过，主树 6 项非性能用例通过。时序诊断记录准备、等待、工作时长、父墙钟和聚合跨度上下界，原持久化设置、阈值和尝试次数保留。见[准备屏障 Evidence](../evidence/stage-c/c-bench-readiness-20261116.md)。
- [x] `4fc70be1` 修后 Windows 主作业的原分片吞吐目标通过，外层套件 7 通过、1 忽略（内部入口）。成功日志未展示 Regime、吞吐或逐分片时序，旧失败因果与精确跨进程跨度待取证。[Windows 复验](../evidence/stage-c/c-bench-readiness-20261116.md#2026-11-16-修后-windows-目标复验)
- [x] 同源码在隔离 Ubuntu runner 原样运行目标并采样，首轮 Regime C 通过，原主作业长尾未复现。[Ubuntu 独立诊断](../evidence/stage-c/c-bench-readiness-20261116.md#2026-11-16-ubuntu-独立诊断)
- [ ] 在失败时收集同类 CPU、I/O、挂载和前序测试数据，或固定宿主配对测量完整前序测试与独立目标执行。保留现有吞吐门、工作负载和 WAL/FULL，待获得可比较数据后再决定修复。

### W82-B-CONTRACT：B1 复验与服务契约冻结前复核

**Owner**：B integrator + Astra 契约审查，机械复验 Sol。**blocked-by**：B1 合并树；**blocks**：公共子门阻塞 B2/B3/B4；Blob 子门仅阻塞 B4 和 D/INT 的相关能力，B82-SDK 汇总仍要求 B 完整验收。
**R/W**：R=已裁定 D1–D11、三新 proto、SDK/daemon 消费点；W=B 原有 schema/gen/注册表/黄金与 conformance 写集、设计冲突记录、Evidence；共享变更由此唯一 owner 集成。
- [x] 复核已合并 B1。维护者 2026-11-16 补充裁定见[设计 §5.5](./w82-b-design-draft.md#55-2026-11-16-补充裁定blob-可实施契约)：应用消息只传引用，Blob 服务逐块鉴权并返回对齐块或末尾短块；有效块上限 65,408 字节，完整编码载荷上限 65,536 字节；显式接收者绑定认证身份；重启后旧令牌失效，禁止按旧路径重开。字段、Rust 编码双界与边界向量见 [B 契约 Evidence](../evidence/stage-e/w82-b-contract-20261116.md)。
- [x] 库消费者按契约注入共享调用绑定与侧带证明。Blob reference ID 和裸 URI 与 holder/recipient 授权分离。当前授权、重启令牌失效、chunk 与资源界均有库级正负例。[B2 五维预算](../evidence/stage-e/w82-b2-llm-gateway-20261116.md) · [B3 工具执行](../evidence/stage-e/w82-b3-tool-service-20261116.md) · [B4 签名 Blob](../evidence/stage-e/w82-b4-blob-service-20261116.md)
- [x] 候选执行 `cargo test -p nlos-schema`、`npm run schema:lint`、`npm run schema:typecheck`、`python tools/check_golden_immutability.py`、`python -m unittest discover -s tests/conformance/schema -p "test_*.py"`，保存工作树回执。
- [x] B1 公共 schema/codec 和 Blob 契约子门通过独立审查。运行时共享调用合同与依赖预锁另由服务库前置工作项验收。
- [x] 提交至 `4fc70be1` 后，原 `npm run schema:check-generated` 退出 0，24 个生成文件与提交基线一致。见[阶段 E 首波回执](./stage-e-progress.md#2026-11-16-首波执行)。
- [x] 以新增 proto 前的可达提交 `6e9f0a9f^` 和候选树执行真实双版本 `sabi_compat_diff.py`，保存输入、JSON 与 digest，并通过黄金不可变检查。两次差异对照与制品见 [B 契约 Evidence](../evidence/stage-e/w82-b-contract-20261116.md)。
- [x] `4fc70be1` 在三平台运行 `sdk/go` 的 `go test ./... -count=1` 均通过，根目录的 `dotnet run --project sdk/csharp/llmos-sabi-probe/llmos-sabi-probe.csproj` 各 30/30。已合并 B1 的结果随历史基线保留。[三平台契约回执](./stage-e-progress.md#2026-11-16-首波执行)

真实 daemon slot、认证与 custody、签名输送、受信根及大参数 materializer 在 [INT 系统验收](#w82-int-dogfood-e2e系统挂载撤销联动与真实消费者) 逐项关闭。

### W82-B-SERVICE-PREREQUISITES：服务库公共前置

**Owner**：公共合同与依赖准备 Sol，独立审查 Astra，根与受影响独立 workspace 锁由 integrator 串行合流。**blocked-by**：B-CONTRACT 的公共 schema/codec 子门。**blocks**：B2/B3/B4 开工。

- [x] 共享调用合同通过独立审查和主树复验。默认拒绝，精确绑定调用身份、方法、目标、能力代际、摘要和时间。各服务自行取当前宿主时间并重新授权。
- [x] 预锁修复版本 `cap-std` / `cap-fs-ext` 4.0.3 与服务所需的 crate 依赖。六份锁、主树三个目标 MSRV 编译与供应链检查通过，冻结制品核验一致。rooted opener 的本机安全测试归 B4。[前置 Evidence](../evidence/stage-e/w82-service-prerequisites-20261116.md)

### W82-B-2：受控 LLM 五维预算网关

**Owner**：服务实现 Sol，预算/崩溃审查 Astra。**blocked-by**：服务库公共前置。**blocks**：B 汇总验收、D、INT。
**R/W**：R=`llm_gateway.proto`、D4/D8、`nlos-resource`；W=`crates/nlos-driver-llm-http/**` 与本包 Evidence，零直接写 `nlos-resource`/schema/daemon。输入已认证上下文，输出四方法服务库、持久预留 journal、报价/衰减及咨询对账。
- [x] 正向：`llm_chat/query_budget/attenuate_budget/record_external_usage`；先持久预留、后发包、权威 consume 唯一硬扣，父子五维不变量；CJK/报价从服务端推导，外部自报只入咨询区。
- [x] 失败：并发准入、provider 超时/断流、持久 settlement intent 后或 consume 后崩溃、SETTLE_REJECTED、重放/同键异摘要。安全：不足零发包、可信子会话绑定与账户 sidecar、咨询与子账户数量有界，原始凭据不出服务边界。
- [x] 执行 `cargo test -p nlos-driver-llm-http`，把上述情形加入该 crate 自动发现的具名测试；归档故障点、实际用量与 quote 差异、重放结果及三式断言。失败尝试 provider 真实计费和旁路调用限制必须保留。
- [x] 独立审查与最终三平台具名验收通过。当前交付为 OBSERVED 测试范围；真实 provider H5 与 STRICT 外部支出另行验收。[B2 最终回执](../evidence/stage-e/w82-b2-llm-gateway-20261116.md#最终三平台验收)

### W82-B-3：沙箱工具执行与持久 Operation

**Owner**：沙箱实现 Sol、安全/取消审查 Astra。**blocked-by**：服务库公共前置与已预锁 sha2。**blocks**：B 汇总、D、INT。大参数的真实引用联动归 INT。
**R/W**：R=`tool_sandbox.proto`、D9、Operation/Wait 契约；W=`crates/nlos-wasm-sandbox/**` 与 Evidence。输入已授权工具/参数，输出 `list_tools/invoke_tool` 服务库及可替换的持久 `ToolOperationStore`。
- [x] 正向：工具目录按 Wasm digest 缓存、per-call 独立宿主、结果可持久重放。失败：持久 dispatch 前取消、运行中 EffectUnknown、完成与取消竞态、deadline 和 journal 崩溃恢复。安全：未知工具与路径/网络逃逸拒绝，stdout 256 KiB、有界 stderr、逐调用写入 8 MiB，非零 epoch 下孤儿自灭。
- [x] 执行 `cargo test -p nlos-wasm-sandbox` 与 `cargo test -p nlos-wasm-sandbox --test escape_matrix`；补齐真实服务角色进程被杀后孤儿终止、同键冲突/不确定不盲重做和逐调用资源测试；记录三平台 spawn+run 分位耗时。
- [x] Evidence 收录三平台新增逃逸矩阵及隔离上界。MCP 外部 server 桥归 DriverProvider；本验证覆盖既有 WASI 导入与受控宿主。[B3 最终回执](../evidence/stage-e/w82-b3-tool-service-20261116.md#最终三平台验收)

### W82-B-4：Capability 约束的大载荷引用

**Owner**：能力实现 Sol，授权/TOCTOU/DoS 审查 Astra。**blocked-by**：服务库公共前置及 Blob schema/codec 子门。**blocks**：B 汇总、D、INT。
**R/W**：R=`blob_reference.proto`、D5 及[设计 §12](./w82-b-design-draft.md#12-l-015-选项-b-的-tcb-增量分析与内存dos-有界性安全论证必备件)、Capability 签名/吊销；W=`crates/nlos-capability/**` 与 Evidence，schema 变更只提给 B integrator。输入受控工作区文件和主体，输出 mint/read/release 库及 additive 令牌表。IdentityAuthority 当前 principal 查询已由独占增量适配并审查。
- [x] 正向：真实双主体授权传递、签名 mint/release、摘要/长度/分块校验、release/TTL 收敛。失败：中途吊销、过期、读次耗尽、进程重启/文件变更。安全：三平台从已授权根安全首次打开并验证替换竞态，覆盖 mint 后换靶、读间改写、越界与跨主体读取、并发 mint/read 耗尽。
- [x] 执行 `cargo test -p nlos-capability`；在既有 DDL/故障套件加入令牌表保护、fd 钉住/块校验、真实授权接收者与未授权主体对照；边界测试使用完整编码长度，不能只断言 chunk 长度。
- [x] Evidence 给出 TCB 增量、连接/令牌/fd/内存上界和永久审计行增长限制。库内 WAV 往返已验；qq-agent 落盘过渡退役归 INT。[B4 最终回执](../evidence/stage-e/w82-b4-blob-service-20261116.md#最终三平台验收)

### W82-B-SERVICES-ACCEPTANCE：三服务库汇总验收

**Owner**：单一 integrator，独立审查 Astra。**blocked-by**：B1、公共前置、B2/B3/B4 库正负例与持久/安全、TCB 和资源边界证据。**blocks**：W82-B DONE 与 B82-SDK。

- [x] 三服务候选与首轮修复经独立审查。B3 关闭取消与同步恢复专项，B4 关闭预留、截止时间、并发取时及受控 WAL 提交尾部专项。[B2 五维预算](../evidence/stage-e/w82-b2-llm-gateway-20261116.md) · [B3 工具执行](../evidence/stage-e/w82-b3-tool-service-20261116.md) · [B4 签名 Blob](../evidence/stage-e/w82-b4-blob-service-20261116.md)
- [x] 跨实例配额修复通过隔离复验与独立增量审查。冷目录和 invoke 共用 authority 配额，首个成功构造固定限额，后续冲突拒绝。[B3 配额证据](../evidence/stage-e/w82-b3-tool-service-20261116.md#同一-authority-的共享宿主配额)
- [x] 主树本机完成初验四包 tests/Clippy/MSRV、六锁和供应链，配额修复后三条沙箱变更受影响复验通过，含全 workspace fmt。初验和后修复的结果分别绑定源快照。[主树回执](./stage-e-progress.md#2026-11-16-三服务库验证)
- [x] 源码 `2b8d0683` 的原生三平台和具名门各 19/19，含工具 latency/escape、Windows 真实 symlink、Linux 正常 `openat2` 与实际注入 ENOSYS 的 fallback；三平台 workspace、ROAD-E-001、严格 Clippy 通过。[第四轮 Rust](https://github.com/cty12356541/llmos/actions/runs/43857200084) · [原生汇总](../evidence/stage-e/artifacts/w82-services-20261116/native-ci-fix3-20261116/ci-summary.json)
- [x] W82-B 库级验收 DONE，A+B 开放 `B82-SDK`。真实 daemon 权威接线、SDK 客户端、Worker 联动和外部 Dogfood 由后续工作包验收。

前三轮失败按原 SHA 保留。第四轮 macOS 持久重放已通过；第三轮 `Busy` 的具体打开阶段和锁持有者仍未知。[本轮回执](./stage-e-progress.md#2026-11-16-三服务库验证)

### W82-D-SDK：Python/TypeScript 完整窄腰与干净安装

**Owner**：SDK Sol；跨语言安全与错误语义审查 Astra。**入口**：B82-SDK 已开放；**blocks**：B82-INT、DEL-SDK。
**R/W**：R=A/B 定稿、已合并 wheel/认证前置件、SDK 等级定义；W=`sdk/python/**`、`sdk/typescript/**`、`tests/conformance/ipc/**` 与 Evidence。新增 `wait/operation/llm_gateway/tool_sandbox/blob_reference` 客户端模块，名称和类型从已合并生成物取得。
- [x] 正向与失败边界（目录协商、认证持久连接、Wait/Operation/LLM/Tool/Blob 客户端、wheel 树外安装与本地 socket 安全边界）已在 macOS 完成本地验收；Py/TS `SDK-3` 保持受限 `PARTIAL_PASS`（live daemon 暂缺三新服务挂载，见下节三项前置缺口）。[Python SDK Evidence](../evidence/stage-e/w82-d-py-sdk-20261121.md) · [TypeScript SDK Evidence](../evidence/stage-e/w82-d-ts-sdk-20261121.md)
- [x] `python3 -m unittest discover -s sdk/python/tests`、`npm run schema:typecheck`、`npm run ipc:test:typescript` / `directory:test:typescript` / `wait-control:test:typescript` / `sabi-v1-1:test:typescript` 与 Python 一致性脚本已在 macOS 接入并实跑通过。
- [x] `python3 sdk/python/scripts/verify_wheel.py` 已按宿主选择解释器并在源码树外、剥离 `PYTHONPATH` 验证 12 个 `*_pb2.py` 与 27Exports；三平台远端 CI 复验待跑。
- [ ] Evidence 已分列 SDK-0..4 与受测平台；wheel 可安装与新增客户端不等于 PyPI/npm 发布，也不自动晋升 SDK-4。

### W82-INT-DOGFOOD-E2E：系统挂载、撤销联动与真实消费者

**单一集成人负责，另由独立审查人复核故障与权限边界。** 外部仓负责人维护 qq-agent。正式验收依赖 B82-INT 及三项前置契约、库和策略。以下清单保留 W82-R3 当时的状态，后续按 R5 复验补齐未覆盖项。
**R/W**：R=各车道回执；W=`crates/nlos-system-control/**`、`crates/nlos-compat-shim/src/sabi_adapter.rs`、Studio 徽标实际文件、根依赖/锁文件、W82 Evidence 与共享治理台账。qq-agent 是单独 Task/write-set，取得对应仓授权后执行，不隐式扩大本仓权限。
- [x] 预检阶段（`W82-INT-WAVE2` `IN_PROGRESS / PARTIAL`）已完成 `nlos-compat-shim` 三保留名映射、Daemon 令牌吊销联动进程树回收（`SystemControlDaemon::reclaim_revoked_capability_workers`）、14 处「13→14 导入」勘误清零与 4 份新证据入账；同时固化阻塞全 8 通道挂载的三项源码前置缺口（`BlobReferenceService` sidecar/非空摘要、`Gateway::handle_wire` schema 与 `attenuate_budget` `ChildSessionBinding`、`CapabilityRights` 分服务策略签认，见 [W82-INT 预检与签认清册](../evidence/stage-e/w82-int-precheck-20261121.md)）。
- [x] `W82-R3` 增量修复与架构定稿草案（`2026-11-21`）：已完成 `GAP-2 Part A` 网关 `Envelope` 编解码对齐修复（[W82-R3-GW-FIX](../evidence/stage-e/w82-r3-gateway-envelope-fix-20261121.md)，`H4`）并起草 [ADR-0028](./adrs/0028-w82-int-service-authorization-and-wire-binding.md)（`PROPOSED / DESIGN`，推荐方案 `1A/2A/3A/4`），待人类维护者显式签认后进入 `W82-R4` 实施 `GAP-1 / GAP-2 Part B / GAP-3`。
- [x] `W82-R5-INT-E2E` 的[候选分支复验](../evidence/stage-e/reviews/w82-r5-20261213.md)完成。已登记的四项选择沿用。候选、规划基线、合流预演和主线证据仍分别记录。
- [ ] 合流前补齐进程退出撤销、取消代次与回执、持久终态唤醒。合流后按主线吞吐判据重验 8 通道服务、认证 principal→会话槽位→权威 CapabilityId 与 C 根 ID，验证签名与 custody 输送、受信 workspace resolver、Blob 大参数 materializer 和重启接线，并完成双 Worker 快慢双脑与外部 `qq-agent` 消费闭环。
- [ ] 真实消费者验证零应用明文 provider key、自建预算库/防火墙/supervisor 可退役；逐个核对旧实现删改与替代路径。模拟消费者可以先验接口，不能代替 qq-agent 真实回执或独立生态。
- [ ] 执行 `cargo test -p nlos-system-control --features daemon`、`cargo test --workspace`、`python scripts/run_road_e001_upgrade_matrix.py`，核对 8 个 N-1 冻结包、16 份封存制品及零源码修改/重编译/重签；新服务失败、吊销、重启与旧客户端兼容必须同时覆盖。
- [ ] 补跑受影响 CI/定时门，运行 `python scripts/lint_claims.py`、`python tools/verify_stage_e_ledger_coverage.py --mode strict`、`git diff --check`。按最终 SHA 汇总每车道 Evidence，更新 stage E/claims/risks/index 与 L0，独立终审后才晋升 W82；E 正式退出仍是另一个人类决定。

## 5. 通往终局的后续交付包

以下排期对应上方[滚动安排](#24-个月滚动安排)。勾选项沿用各包原有受测范围。新增子项是管理建议，开工时登记实际 Task、Attempt、负责人和基线，沿用父包的证据目录及审查要求。

### 首个双周

**本轮已于 2026-12-13 开工。** `T0` 按上海日期计算。2026-12-27 复核两周交件，2027-01-12、02-11 和 03-13 分别复盘第 30、60 和 90 天。每次以真实结果决定下一批投入。

- [x] `DEL-ECO-DEPS` 与 `DEL-ECO-ISOLATED` 先在 macOS 验证两套拒绝门，四个交付根的独立构建和升级矩阵已通过三平台复验。见[交件及限制](../evidence/stage-e/e-eco-002-isolated-builds-20261213.md)。
- [x] `DEL-CAP-WINDOW` [三轮复验](../evidence/stage-b/b-plan-003-cross-plan-window-20261213.md)通过。实际批准与占用均为 1、1、2。[万节点整轮对照](../evidence/stage-b/b-plan-003-cross-plan-window-20261213.md)通过后，常驻驱动已用有界选择，保留全量诊断。
- [x] `DEL-SDK-API` 首个[树外客户端](../evidence/stage-e/e-sdk-001-installed-channel-20261213.md)先在 macOS 用 Python 3.12、3.13 验证真实通道调用、同键重放与重连。三平台均已用 Python 3.13 分别构建和隔离安装后复验。Python 保持内部候选，待验证其他服务和统一发行包。
- [x] `DEL-UX-TRACE` [复现了两处派发缺口](../evidence/stage-d/d-omnibar-002-desktop-preview-20261213.md)。命令面板明确未提交，已验证工作站会话、草稿与目录隔离。创建新任务仍待接线。
- [x] `DEL-CTRL-REPLAY` [原号查回执](../evidence/stage-d/d-ipc-002-command-ownership-20261213.md)通过。已验证同一服务进程内断开重连、身份隔离、同号变参拒绝和四入口独立对照。重启恢复另验。`DEL-CTRL-NL` 已用独立命令号在同一目标上依次暂停和恢复。
- [x] `DEL-UX-RECONCILE` 的[工作站查证](../evidence/stage-d/d-ipc-002-command-ownership-20261213.md)通过 42 项模拟宿主场景和独立原生测试。未决操作只查原号。真实桌面整机与重启恢复另验。
- [x] `DEL-EXT-PREP` 已登记[首轮资源与交接清单](#首轮资源与交接清单)。[本机试制](../evidence/stage-e/e-dist-001-macos-shell-20261213.md)核对了 macOS arm64 桌面壳，独立设备、发行权限和人类接手待落实。
- [x] `W82-R5-SNAPSHOT-CROSSCHECK` [七组数据双判与八通道对照](../evidence/stage-e/reviews/w82-r5-20261213.md)完成。候选继续返修，未并入主线。
- [x] `DEL-DATA-APP` [离线带图报告](../evidence/stage-e/e-data-001-offline-report-20261213.md)已用两组输入验证创建、重开、修改、检索和导出。首轮只测应用快照。后续的[宿主保存与恢复](../evidence/stage-e/e-data-002-installed-reports-20261214.md)已通过单机验证。
- [x] 2026-12-14 · `DEL-DIST-RUN` 和 `DEL-UX-LOCAL` 完成 [macOS arm64 内部交接](../evidence/stage-e/e-dist-002-macos-survey-20261214.md)。应用、说明书、[离线练习包](../../desktop/README.md#生成离线练习包)与[试用表](../../desktop/guide/试用记录.html)已就绪。正式第 60 天验收仍需换人换机。

**用一份报告复现两处问题。** 把两个独立处理步骤拆到两个计划。全局窗口为 1 时，最多一个步骤先进入执行准备。再让两个样板应用接受独立构建审计，故意引入内部库时必须拒绝。先按[评审附件](../evidence/stage-e/reviews/nlos-evaluation-20261213-artifacts/window.rs)和原清单复现，保留失败版本。首轮只需最小输入，完整报告在第 60 天验收。

第 1–2 天固定版本并取失败样本。第 3–10 天由调度与兼容负责人分别修复。集成人、SDK 与桌面负责人、维护者可从首日并行核对，先只读或用隔离环境。第 11–14 天换人重跑正反例，逐项决定合入、返修或保留候选。

| 子项与负责人 | 独占范围或只读输入 | 首轮交件与放行条件 |
|---|---|---|
| `DEL-CAP-WINDOW` 调度 | [选择器](../../crates/nlos-plan/src/scheduler.rs)、[物化驱动](../../crates/nlos-system-control/src/materialization_driver.rs)与[驱动测试](../../crates/nlos-system-control/tests/daemon_materialization.rs) | 一计划两节点窗口 1、两计划各一节点窗口 1 与 2，首轮批准依次为 **1、1、2**。通过下面的恢复和公平性测试才接入有界选择器 |
| `DEL-ECO-DEPS` 兼容 | [Python 审计](../../scripts/run_road_e001_upgrade_matrix.py)、[Rust 门禁](../../tests/stage_e_road_e001_upgrade_gate/tests/road_e001_zero_recompile_upgrade_gate.rs)及隔离测试，仅读取[参考包](../../examples/ecosystem-apps/) | 两套检查都能识别原版本的两个违规应用，应用与驱动各有拒绝用例。检查器先单独验收，修复参考包后一并合入主线。保留 16 份文件快照，8 个冻结包原样不动 |
| `W82-R5-INT-E2E` 集成人 | 复用已有任务，先比较主线、候选、[ADR-0028](./adrs/0028-w82-int-service-authorization-and-wire-binding.md)与 CI 规则 | 逐项标注已复现、不支持、未验证和缺少的授权。交独立复核后再合流，只有最终树通过的项目才更新主线结论 |
| `DEL-UX-TRACE` 桌面 | 只读[面板提交](../../desktop/src/main.ts)、可信确认、守护进程及现有测试 | 各追踪一次直接后台和需要确认的提交，指出实际任务首次缺失的位置。区分源码检查、模拟测试与真实桌面运行，给出最小改动清单 |
| `DEL-EXT-PREP` 维护者 | 只读 DEL-EXT、[资源提案](./adrs/0029-del-res-host-resource-controller-topology.md)及发行清单 | 列出签名与注册表授权、平台设备、委托权限、外部开发者、试点和第二维护者的责任人、最早可用期与替代试验。缺项标明影响和复查日 |

**席位如何算。** 在整个准入域先统计已有占用，含排在末尾的计划和在途请求。复用原请求不重复扣减。反转计划顺序、连续调度、取消与在途交错、重启、缩窗至零再恢复都要测。缩窗低于已有占用时停止新增，允许原请求收敛。记录持续就绪的小计划等了几轮，检验有无饥饿。

**依赖如何查。** 按 [ADR-0027 §2.4](./adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md#L151)逐包检查解析后的依赖图，覆盖 `nlos-task`、`nlos-cell` 等私有路径。把测试宿主与交付包分开。在 SDK 缺接口时，保留失败样本并把最小公开接口交给 SDK 负责人。禁止靠改白名单或重封旧包通过。

**分支如何合流。** [R5 记录](../evidence/stage-e/reviews/w82-r5-20261213.md)核实共同基线 `ed4a12657` 和候选 `390064145`。保留主线按连接绑定的控制命令归属和候选的异步处理，先修子进程退出与工具取消。作业隔离独立评审，保留原性能门。合流保留 12 月反例与收窄的声明，重验协议、黄金语料、三平台、权限、重启和兼容。外部回复及授权的 `qq-agent` 实测单列。

### 前 90 天的三次验收

| 复盘 | 演示人和试验 | 交付物及未通过时的选择 |
|---|---|---|
| 第 30 天 | 独立复核人从干净基线重跑两个反例。集成人按 §4 比较候选和合并结果，确定首个宿主与 SDK 组合 | 交回归测试、依赖图、受测版本清单。窗口未过则停性能接入，依赖未过则停独立性声明。其余准备继续 |
| 第 60 天 | 发行负责人交给另一人内部安装包、SDK 和说明书。在无源码树、无模型凭据且禁止访问模型的机器上离线导入、并发修订、强制终止和重开 | 程序实际生成一份可读报告，同版本竞争只接受一个提交。记录制品、报告摘要与恢复时间，卸载后数据可读。只能在开发机跑就优先修安装或公开接口 |
| 第 90 天 | 非开发者用真实桌面编辑提案、授权后台同步、暂停和恢复。测试端点完成写入后丢弃首次回复，重启核对，第二人重开报告并回滚宿主 | 交脱敏任务轨迹、回执、端点记录、费用和回滚前后摘要。拒绝和过期零业务写入。结果未知时暂停该操作并展示查证入口。缺任一环，仅开放已通过的本地操作 |

通过各自前置的工作可以并行。建议第 2–3 个双周优先做好树外安装和离线数据，第 4–5 个双周贯通桌面和故障恢复，第 6 个双周交给非开发者与接手人复验。剩余时间用于重跑失败用例。

#### 并行分工与验收顺序

岗位按任务划分，维护者在开工前登记实际接单人。人手不足时，一人可按依赖顺序接手多个工作包，保留独立复核。这里只列各负责人可改动的范围，共享文件归 §3 的集成人。

| 子项与负责人 | 何时启动，改动范围 | 验收与下一步 |
|---|---|---|
| `DEL-SDK-API` SDK 负责人 | 从现有 SDK 建内部候选，与拒绝用例并行。只补确实缺少的公开封装和一致性测试。新增协议语义先评审，交协议集成人合入 | 树外最小客户端只用公开包完成调用。缺口逐语言登记，阻塞对应消费方 |
| `DEL-ECO-ISOLATED` 参考包负责人 | 拒绝用例和所需 SDK 就绪后，只改参考应用、驱动和独立构建测试，依赖清单交集成人 | 两个应用和两个驱动仅靠允许的公开依赖在树外构建。保留原违规样本作回归，通过后才恢复相应独立性结论 |
| `DEL-DATA-APP` 应用开发者 | SDK 和数据契约可用后，独占独立应用包、清单、脱敏样本与业务断言。不得链接内核私有库 | 输入两组不同的现场记录和图片，实际输出须分别命中各自的编号、修订与附件。离线可编辑、重开、检索与导出 |
| `DEL-DIST-RUN` 宿主执行负责人 | 内部安装器和包入口确定后，负责宿主加载、受控启动与端到端测试。先查[现有模拟路径](../../crates/nlos-slice-k/src/payload.rs)，再确定最小实现写集 | 安装后由另一人提供未预置输入。核对签名包入口、实际进程或受控运行时、输入、报告和回执。禁用真实入口时应失败，防止模拟回执误过 |
| `DEL-UX-LOCAL` 桌面与控制负责人 | 本地试验使用已安装应用、数据接口与实际控制器。分开实现桌面提交和守护进程控制，入口由集成人合并 | 本地任务在全局窗口回归通过后验收。对应服务挂载和对账通过后再验外部同步。两者分开记录 |

**第 60 天准备进展 · 2026-12-14**　签封后新输入、单库竞争写、客户端强杀、备份另库恢复和同版回装已有[本机回执](../evidence/stage-e/e-data-002-installed-reports-20261214.md)。待验事项见[下一轮交接](#下一轮交接)。这次技术演练不提前关闭第 60 天及第 90 天验收。

**第 60 天验收由应用、宿主与发行三方共同交件。** 新输入须在制品冻结后提供。现场看不到应用实际执行、缺少正确报告或无法重开原数据时，保留为部分验证。

#### 第 90 天须复验的四条路径

- **发行和数据**　`DEL-DIST` 与 `DEL-SDK` 先提供同版本的内部宿主、可安装 SDK、包清单和诊断方法。`DEL-DATA` 负责授权导入、修订冲突、离线搜索与撤权后不可见。在继承环境与干净环境各跑一次无模型测试，记录代理变量是否影响结果，保留原失败记录。
- **桌面与控制**　`DEL-UX` 根据追踪结果接通两条提交路径。发布者、签名和应用 ID 来自安装记录。非开发者通过自然语言和 GUI 操作任务，测试人员再用 CLI 与 API 查询、控制同一任务，用 TaskId 串起 Attempt、命令、Operation、Artifact 版本和 Receipt。分别测派发前取消、派发后停止或补偿、断连后按原命令查询。未接通的控制明确显示不可用。
- **同步与对账**　W82 集成人可先用独立测试端点保存执行记录和模拟账单。对应挂载复验后，核对任务、预算预留、执行授权和外部证明的绑定。两个尝试竞争并丢失回复时，端点只写一次、只计一次费。按 [ADR-0017](./adrs/0017-resource-operation-cross-authority-prepare-finalize.md)由原服务负责恢复。缺证明时冻结结果，禁止盲重试。实际模型回复与真实服务商账单另取证。
- **容量与资源**　`DEL-CAP` 在窗口通过后接入 `select_bounded`，保留全量诊断。按同一机器、数据和负载对比整轮 p95/p99、首次等待、邻近计划和取消延迟。若准入结果改变或超出预定预算，回退快路径并保留正确性修复。宿主控制器按下方 DEL-RES 单独推进。

### 从内部试用到长期支持

1. **第 4–6 个月，验证第三方应用跨版本运行。** 给独立开发者候选制品和公开文档，记录从安装到首次产出的时间、求助与接口缺口。保留构建日志与发布者签名。用新的测试批次冻结真实 N−1 程序，先产生业务结果，再只升级宿主到 N，用新输入重跑。核对进程启动、业务输出、安装身份与历史数据。旧包零重编译、重打包、重签。摘要相同或模拟提供方回执只能证明对应环节。
2. **第 7–12 个月，逐项兑现发行范围。** 将实际跑通的组合写成 OS、架构、运行时、SDK 版本和功能矩阵。按 DEL-DIST 和 DEL-SDK 检验签名、渠道、更新、撤回与维护承诺。资源限制须有宿主实测或用户可见的降级。让非开发者用命令面板和手工操作分别完成跨应用任务，实测中文输入、键盘、读屏和断网恢复。
3. **第 13–18 个月，分开验证用户和开发者。** DEL-FIELD 先取得参与及数据授权，约定值班、停用和数据恢复责任。DEL-ECO 让独立团队仅用正式制品再验自选应用。内部样板、外部集成消费者和独立团队分开统计。暂按下方建议的连续 30 天、两个独立团队准备，样本规模待维护者确认。
4. **第 19–24 个月，决定哪些能力能长期维护。** 比较连续发行版本，逐项登记新增用户能力的提供方、所需内核改动、升级成功数和退出原因。第二位人类维护者只凭交接材料完成密钥轮换、恢复和发布演练。缺少独立接手或持续维护资源的组合注明限期支持，安排迁移或撤回。
5. **跨过首个规划期，仍按系统完整性取舍。** 数据负责人先验两台设备离线编辑、重连冲突和撤权。设备负责人凭真实台架检验租约失联与隔离。分布式负责人测跨地域迁移、分区恢复与资源争用。出现跨组织需求时，由生态负责人提交联邦身份、清算和治理方案。每项以受测原型及 ADR 决定扩展范围，保留 [v0.5 §29.2](../design/06-架构设计总纲-v0.5.md#292-v05-延后实现但必须保留接口)的演进接口。

### DEL-BASE：规范到实际产品的覆盖审计（承接 B/C/D/E）

**架构与事实核验负责人**可独立于 W82 核对 v0.5、进度、声明、风险和证据，按各权威对象分配修订。各包定范围前复查差距。覆盖审计表 3B 的签认前提按 R5 对照结果判定，已有合规决定直接沿用。
- [x] 已完成首轮只读覆盖审计产出 [DEL-BASE 规范到实际产品覆盖审计报告](./del-base-coverage-audit.md)，覆盖“需求→能力→现有 Evidence→缺口→本计划包→release profile”映射、逐条核对 U-1..U-14 与风险台账，并在本计划与 [README](./README.md) 挂接索引入口；**`W82-R3` 已完成表 3A 共享台账首轮校准**（注册 3 份新证据至 `220`、将 17 份零引用已入库证据回填至 `claims.yaml`、并同步校准 `ADR-0027` / `w82-b-design-draft` / `language-sdk-support-plan` / `risks` / `exit-unknown-risks`）；**`2026-11-22` `W82-R4-IND` 已同步 4 路独立工程加固实证至 `224` 份证据**（回填 `claims.yaml`、`risks.yaml`、`del-res-resource-profile.md`、`exit-unknown-risks.md`）。
- [ ] 沿用候选已登记的 [ADR-0028](./adrs/0028-w82-int-service-authorization-and-wire-binding.md) 决定，结合 W82-R5 返修和合流树实测，按权威对象继续闭环表 3B 与架构缺口修订。验收：§1.1 十类完整性目标与 §28 全部 ROAD 门有归属，未知项有 owner/调查命令/裁定条件；`lint_claims.py` 与 strict 覆盖率通过。不得用全局百分比或同名第二份规范替代缺口。

### DEL-DIST：独立发行、安装和升级（承接 B/D/E）

**发行负责人和供应链复核人**先清点 nlos-up、desktop、包更新与回滚。先限本地试用，对应服务核验后才接入受控测试端点。正式发行依赖 W82-INT、DEL-BASE、候选桌面实测与 DEL-EXT 签名资质。写集含 DEL-DIST-RUN 确认的宿主执行缺口、发行脚本、CI、安装配置、用户文档及证据。
- [x] 在 Apple 芯片 Mac 上生成[可核验的内部安装盘](../evidence/stage-e/e-dist-002-macos-survey-20261214.md)，以同源的两份独立签封验证安装、替换、回装和保留资料。CI 增设 macOS 实包作业。仅本机临时签名。
- [ ] 先清点现有制品/构建/更新链，定义 Windows/macOS/Linux 支持 profile；交付可校验制品、SBOM、干净宿主安装/首次启动/凭据托管/升级/回滚/卸载入口，无源码树和开发工具隐式依赖。
- [ ] 验收正向为三平台安装到用户完成应用任务；失败为断网、缺依赖、部分升级、低磁盘和恢复；安全为签名不符/降级/污染安装路径拒绝、卸载保护用户数据。复用 `npm --prefix desktop run build`、现有 Rust 门及升级矩阵，新增真实安装/升级 CI job。
- [ ] Evidence 记录制品 hash、OS/架构、安装日志、回滚前后数据 digest；无签名可作为明确标记的内部试用制品，不作正式签名发行 Claim。

### DEL-SDK：可独立消费的官方开发者平台（承接 B/E）

**SDK 负责人和契约复核人**依据现有探针和等级定义提供内部候选。正式支持依赖 W82-D/INT、DEL-BASE、真实消费记录、发布账号和维护政策。按[官方 SDK 晋级条件](./language-sdk-support-plan.md#gate-d是否晋级官方-sdk)逐个组合评审。写集含 DEL-SDK-API 的公开封装与测试、发布元数据、CI、开发文档和测试工具。
- [ ] 交付固定 profile 的 Rust/TS/Python 包、发布/撤回/迁移策略、debug/trace/Receipt 教程及 conformance kit；Go/C# 先核既有黄金探针，只有真实消费需求与维护 owner 才补 IPC→SABI→SDK-4，其他语言按需求调查。
- [ ] 验收为独立临时项目仅使用发布制品开发、调试、打包应用；覆盖三平台错误/cancel/uncertain/版本协商和破坏性升级拒绝；登记包版本/注册表回执/摘要及支持矩阵。不得把 checked-in 生成物或本地 wheel 当正式发布。

### DEL-DATA：持久用户数据、检索与多模态工作流（承接 B/C/D）

**数据负责人和权限复核人**先按 DEL-BASE 核对 Artifact、Context、检索、同步和现有实测。外部多媒体路径依赖 W82-B4/INT。写集限数据工具、定位到的缺口及其测试。DEL-DATA-APP 另由应用开发者独占，只通过公开接口访问数据。禁止引入未经裁定的第二数据权威。
- [x] 离线快照处理通过[树外验证](../evidence/stage-e/e-data-001-offline-report-20261213.md)。旧包入口仍为工作流说明。本次实际执行使用另行签封的两个新批次，旧封存保持原样。
- [x] [同一账户的实包验证](../evidence/stage-e/e-data-002-installed-reports-20261214.md)完成。两个客户端同时提交同版编辑，只推进一次并保留另一笔。强杀后原号可查，回装后两份报告和图片一致。撤权后原会话无法检索或导出。
- [ ] 由独立操作者带新材料重验，补齐另一台设备、离线恢复体验和误操作记录。
- [ ] 复验文档、图片、音频/视频引用从导入→应用处理→搜索→共享→导出/删除/恢复的连续路径；调查并裁定索引失效、配额/GC、备份恢复、跨设备冲突和多媒体 codec 边界，再给出最小缺口修复。
- [ ] 验收覆盖离线/重连、重复同步、损坏 blob、并发 GC（U-12）、低磁盘、删除后索引撤回、权限变化后检索不可泄漏、出处/taint 保留；复用相关 artifact/search/semantic crate 测试并增加端到端数据 corpus。
- [ ] Evidence 给出前后 digest、恢复点/恢复时间、索引重建耗时及隐私边界；大文件和长期数据增长必须实测，样板小数据通过不作全容量声明。

### DEL-UX：非开发者完整桌面使用闭环（承接 D）

**桌面负责人和可信界面复核人**依据阶段 D 既有门验证实际用户操作。追踪可立即开始。安装实测依赖 DEL-BASE、DEL-DATA 接口、内部候选及对应控制路径，正式发行后再重跑。桌面组只改界面、说明和回归，控制组独占对应执行器与测试，共享入口按 §3 合入。
- [x] 用[独立巡检窗口](../evidence/stage-e/e-data-002-installed-reports-20261214.md)验证原生示例录入、修订、搜索、导出、撤权和后台错误恢复。试用表只记录材料类别、步骤、用时和所需协助。普通用户实测、系统文件面板修正后的实机复验和通用工作站派发另验。
- [ ] 先复验窗口/通知/设置/搜索/Task Space/手工调度、NL 计划预览编辑、成本/权限、离线恢复、多模态、CJK 和无障碍；以用户任务发现缺口，不重做已验证工作站。
- [ ] 验收为无需编排知识完成多应用前后台任务、随时查看/暂停/撤销并得到一致 Receipt；失败包括 provider 离线/误解意图/授权拒绝/任务恢复；安全包括注入内容不能伪造 Z4、辅助技术与输入法不能误确认高风险动作。
- [ ] Evidence 录屏/任务记录须脱敏，区分自动化与真实用户；补足物理 macOS 手势、屏幕阅读器/键盘操作与安装后实际使用，现有 1,000 轮浸泡不替代持续用户研究。

### DEL-RES：现代资源与可控执行的生产边界（承接 B/C）

**Owner/依赖**：资源实现 Sol、跨宿主执法审查 Astra；依赖 DEL-BASE；硬件侧依赖 DEL-EXT。R=ResourceGroup/controller、ResourceAccount、Capacity/Device lease 与 RISK-B-03/10；W=定位后的 controller/driver 适配与测试。
- [ ] 首月准备平台权限、可复现实验和决策材料。签认后争取在第 4–6 个月用一个具备授权的宿主验证限额与故障恢复。第 7–12 个月逐平台复验，交给 DEL-CAP 测整机压力与控制延迟。缺权限的组合只报告实测降级范围。
- [x] 首轮产出 12 维 x 3 平台资源能力画像与基线审计（[DEL-RES 资源边界画像](./del-res-resource-profile.md) `IN_PROGRESS / DESIGN`、[B-RES-PROFILE-AUDIT](../evidence/stage-b/b-res-profile-audit-20261121.md) `H3`：`nlos-resource` `61` + `nlos-lease` `30` + `nlos-wasm-sandbox` `97` = `188` macOS 测试通过），实证零 OS `cgroup v2`/`JobObject`/`setrlimit` 宿主执行器实装并明确 `COOPERATIVE`/fail-closed 降档策略。
- [x] `2026-11-22` `W82-R4-IND / DEL-RES-ATTN-CTRL`（[D-NOTIFY-ATTN-001](../evidence/stage-d/d-notify-attention-policy-20261122.md)，`H4`）在 `crates/nlos-notify/src/attention.rs` 落地第 12 维人类注意力 `AttentionPolicyController` 边车策略引擎与 `attention-policy.db` v1（`WAL+FULL` 不可变审计、双队列隔离、跨午夜静默时段、同类聚合、单应用/全局频控、付费绕过/伪造 `ConsentPrompt` 拒接，`nlos-notify` `42 passed`）；桌面 Tauri `Z4`/UI 与分发总线真实连线（`DEL-UX`）及真实人类试用（`DEL-FIELD`, `H8=0`）仍未完成，整机/UI 端维持受限分级。
- [ ] [ADR-0029 §6–7](./adrs/0029-del-res-host-resource-controller-topology.md#6-维护者签认矩阵) 仍为 `PROPOSED`。签认后先完成 Lane-RES-1 契约，再并行推进 Linux cgroup v2、Windows Job 和 macOS 降级与存储救援池，最后由 Lane-RES-INT 接入执行及回执。Linux 需要委托权限，Windows FFI 另需独立 ADR。严格模式无法兑现时拒绝，协作模式显示限制。
- [ ] 验收包含争抢、pressure/reclaim/OOM、父子配额、取消/迟到回调、Windows breakaway/跨权限与设备租约失联；证明资源守恒和兄弟故障隔离，不能以 token 预算代替系统资源。
- [ ] Evidence 记录宿主权限与硬件、分维 meter/Receipt、旁路尝试和损失界；设备无法物理撤销时明确隔离/停用，不宣称物理副作用已擦除。

### DEL-CAP：容量、分布式可靠性与真实硬件（承接 C）

**性能与可靠性负责人**先处理窗口正确性和驱动测量。完整容量结论依赖 DEL-BASE 与 DEL-RES 的可测范围。真机、WAN、断电依赖 DEL-EXT。读取 U-1/U-4/U-5/U-11、ScaleProfile 与 H6，写集限调度缺口、探针、故障注入、最小修复和证据。
- [x] `2026-11-22` `W82-R4-IND` 在单机 macOS `--release` 完成两项规模瓶颈加固（[B-RUNTIME-U11](../evidence/stage-b/b-runtime-u11-o1-purge-and-wake-storm-20261122.md) `H4`：`nlos-runtime-tokio` 终态 wait 清理 `O(n²)->O(k)`、`deliver` `O(1)`、`100K` 同时唤醒风暴 + 全量清理 `wake_settle=85.971ms` / `4` host threads、`batch_cancel` `100K/10K=0.58x`；[C-SCHED-002](../evidence/stage-c/c-sched-002-indexed-select-scale-20261122.md) `H4`：`nlos-plan` `SCHEMA_VERSION=9` 下新增 `plan_nodes_state_order` 覆盖索引与 `select_bounded` 6 路游标零 Temp B-Tree 归并，`100K` 并发提速 `216.32x–749.87x` / 单线程 `517.85x–744.63x` 且与 `select()` 100% 等价）。
- [x] 2026-12-13 · `DEL-CAP-BOUNDED` 接入[有界选择与存储错误退避](../evidence/stage-b/b-plan-003-cross-plan-window-20261213.md)。在同库 10K、窗口 1 下两种顺序各 900 条请求记录一致，14 项本机相对预算通过。
- [ ] 先复验三平台 CI、Linux/macOS 8-Cell、`100K@50%` 完整细胞回收再入场、`nlos-system-control` `apply_plan_revision_ungated`/`UnlinkedReclaimResidency` 及 `2026-11-16` Regime B/C 根因；硬件允许后跑 1M，不将云 runner 或单机 macOS 推断为裸金属/WAN。
- [ ] 复用 workflow 的 `cargo test --release --no-fail-fast -p nlos-plan --test tasknode_scale_probe -- --include-ignored --nocapture` 及 task/runtime 探针；针对 stale epoch、双主、fanout storm、provider stall、迁移重启和真实 durability barrier 增补场景。
- [ ] 输出每节点 metadata、RSS/磁盘、p50/p95/p99、CPU/I/O、恢复扫描/控制可用性与损失界；保留原 `select()` 全量诊断接口与 `select_bounded` 分域对照，必要优化以 before/after 证据验收。物理断电、M4/M6/M8 校准、STONITH 各自独立取证，不用 Layer 2 代替。

### DEL-FIELD：真实多用户长期运行与运维（承接 C/D/E）

**Owner/依赖**：可靠性 Sol、隐私/生产准入审查 Astra，人类试点负责人；依赖 DEL-DIST/SDK/DATA/UX/RES/CAP 的受测 profile。R=部署/备份/恢复/审计与风险；W=运维工具、监测、runbook、脱敏 field Evidence。
- [ ] 调查并登记真实用户/组织、设备、数据授权和支持责任；交付用户/租户隔离、密钥轮换、备份恢复、诊断包、配额/告警、升级维护和事故处置链，在明确范围内持续运行。
- [ ] 验收覆盖多用户交叉访问拒绝、后台任务长时运行、provider 失效、网络分区、空间增长、值班接手和恢复演练；按实际服务 profile 记录可用性/延迟/成本/丢失界，不给全系统统一假 SLO。
- [ ] **待维护者确认的试点建议，非规范**：首轮连续 30 天；期间至少一次升级、回滚、凭据轮换、备份恢复与失联演练；已确认越权、不可恢复数据丢失、无法解释的重复副作用均须修复后重验。H8 仅授予实际现场验证过的 claim。

### DEL-ECO：独立第三方生态、兼容与治理（承接 E）

**生态负责人和独立开发者**先在候选上试作，由供应链与兼容复核人独立检查。正式验收依赖 DEL-SDK/DIST 和 DEL-BASE，公网商店另需 DEL-EXT 与安全准入。读取样板、商店、PKI、认证和迁移资料，依赖检查与参考包修复按首轮分工，后续写集限生态工具、治理流程和证据。
- [x] `2026-11-22` `W82-R4-IND / DEL-ECO-PURE-CODE`（[E-ECO-001](../evidence/stage-e/e-eco-001-road-a003-pure-code-no-model-20261122.md)，`H4`）在单机 macOS 交付仓内无头 `ROAD-A-003` 零模型纯代码 E2E 闭环（`crates/nlos-slice-k/tests/road_a003_pure_code_e2e.rs`，`cargo tree` 零 LLM/HTTP 客户端、双跳 `.env_clear()` 子进程零密钥/代理变量，完成签名安装、Fast 写 Artifact Rev 1、`SIGKILL` 恢复写 Rev 2、门控卸载与双版本保留，`nlos-slice-k` `129 passed / 18 ignored`）；Linux/Windows 实机与外部独立第三方团队正式交付验收（`H8=0`）仍待后续推进。
- [ ] 招募不掌握内核内部实现的开发者自行定义未预设应用，覆盖后台/交互/多组件/数据/驱动组合；记录遇到的协议缺口，优先公开 SABI 演进或核外扩展，不以为某应用定制内核通过验收。
- [ ] 分别验收发现、安装、权限、组合、持续运行、撤回、升级、回滚和卸载。按 [ADR-0027 §2.4](./adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md#L151) 在至少两个多组件应用和两个用户态驱动上复验真实旧包，含兼容转换、驱动失联对账及热插拔。公开商店另验恶意包拒绝、签名根轮换、举报撤回、灾备审计和依赖维护。
- [ ] 显式覆盖无模型场景（外部独立团队 + 正式发行宿主）：在不配置模型 provider/凭据且封禁其访问的干净受测 profile 中，由独立第三方开发者安装确定性 pure-code 应用，运行本地代码/小 IPC Fast 路径、生成并持久化用户 Artifact，强制终止后恢复并核对数据 digest，最后卸载并核验后台/权限回收及用户数据保留。归档无 provider 调用的网络/审计记录与完整生命周期 Receipt；对应 [ROAD-A-003](../design/06-架构设计总纲-v0.5.md#281-阶段-a启动微内核)、[§27 Fast 路径](../design/06-架构设计总纲-v0.5.md#27-性能与工作负载类别)及 NLOS-GEN-001，这是场景覆盖而非用应用数量证明通用性。
- [ ] **待维护者确认的生态建议，非规范**：至少两个互不受同一实现控制域支配的真实开发者团队完成独立复现；数量只是样本下限，最终看未预见能力是否无需改内核、能力增长来源及跨版本存活证据，不以任意应用数冒充通用性。

### DEL-EXT：外部资源、长期承诺与维护接续（横切 C/D/E）

**Owner/依赖**：人类维护者负责账号/设备/组织，调查 Sol、信任边界审查 Astra；资源清点可先行，正式承诺需相应 Evidence。R=U-1..5/10、RISK-B-05/08/09；W=发行/硬件/交接清单与权威风险更新。
- [ ] 分别产出物理断电/WAN/设备复位台架方案、macOS 实机/原生签名资质路径、包注册表发布权限、生产 provider/TEE 信任边界和第二维护者接手计划；列负责人、获得条件、费用/凭据保管及不具备时允许的受限 profile。
- [ ] 各项验收用实际硬件报告、原生签名/公证结果、真实注册表回执或第二人类独立恢复/发布演练；Agent 数量不算组织去集中化。W81 签字材料可独立备齐，但不得由计划自动签字。
- [ ] 全球联邦/跨组织清算、完整设备生态与知识表达性证明分别先调查适用范围/信任模型/证明义务，交 ADR 候选和受测 PoC；未获方案裁定不承诺实现，不能将整个长期范围丢给一个无 owner 的“以后”。

#### 首轮资源与交接清单

2026-12-13 初查 · `DEL-EXT-PREP` · 下次复查 **2026-12-27**（上海）。下表为岗位分工。已具备的本机环境可立即复验。其余项目尚未取得具名负责人确认、授权证明、设备预约或报价，最早可用期和费用均记为未定。日期到达时重新评估范围，不能自动升级证据等级。

**首个内部组合选 macOS arm64 与 Python 3.13。** [本机巡检应用](../evidence/stage-e/e-dist-002-macos-survey-20261214.md)已把安装、实际程序和[持久报告](../evidence/stage-e/e-data-002-installed-reports-20261214.md)接通。试用者无需安装 Python。[独立 SDK 客户端](../evidence/stage-e/e-sdk-001-installed-channel-20261213.md)与守护进程的通道验证单独计证，尚未形成统一发行包。

| 责任岗位 | 最早可用与待取得条件 | 当前能做的试验与暂不放行的范围 |
|---|---|---|
| 发行负责人、签名保管人 | 开发机已可用。独立 Mac、Windows 和 Linux 设备及原生发行资质未定。须登记签名主体、证书托管、时间戳与撤销流程 | [巡检试用盘](../evidence/stage-e/e-dist-002-macos-survey-20261214.md)限内部交接。工作站继续使用[原预检](../../desktop/scripts/build-trial-bundle.sh)和 [Windows 入口](../../desktop/scripts/build-trial-bundle.ps1)。独立机器、正式签名及跨版本恢复另验 |
| SDK 与包注册表维护人 | 隔离 wheel 现可测。包名控制权、发布与撤回权限、第二位复核人未定 | 用本地制品和锁定依赖验证安装。公开可下载、兼容支持期和正式 SDK 身份待实际注册表回执 |
| 资源与平台负责人 | [ADR-0029](./adrs/0029-del-res-host-resource-controller-topology.md)待裁定。Linux cgroup v2 委托、Windows Job 所需 FFI 决策与受控主机未定 | 先验证记账、冲突拒绝和明确降级。macOS 普通进程试验不证明整机强制限额 |
| 可靠性与设备负责人 | 物理断电台架、独立 WAN 链路和可复位设备未定。须有测试设备清单、隔离数据与恢复方案 | [断电模拟](../../.github/workflows/power-loss-simulation.yml)、进程故障与本机链路可先测。保留断点、重启时间和前后摘要。物理丢电、设备复位与真实跨地域结论待实机 |
| 服务负责人、数据保管人 | [回环端点](../evidence/stage-e/reviews/w82-r5-20261213.md)已可用。外部消费者仓、受控供应商、预算、数据用途与可信执行环境证明未定 | 先用合成输入查授权、超时、撤销和原号查询。不宣称真实外部回复、计费或硬件证明 |
| 生态与试点负责人 | 独立开发者和非开发者试点均未落实。先确认参与许可、脱敏输入及退出安排 | 以[试用指南和记录表](../../desktop/guide/index.html)进行首次现场复验。程序模拟与自动化操作另记。H8 仍为零 |
| 人类维护者、第二接手人 | 仓库文档和重跑命令已可交接，第二位人类维护者及恢复权限未定 | 接手人应独立从指定提交重建，恢复一份报告、核对摘要、演练升级失败回滚，记录卡点。自动化复核不计入第二人验收 |

确认分工后只在清单登记负责人、权限范围、有效期、成本上限和脱敏回执位置。签名密钥与发布凭据由相应保管人托管，凭据不入库。原生发行、注册表发布、长期冻结和阶段退出分别裁定。

#### 下一轮交接

1. **发行负责人**在 2026-12-27 复查设备、签名条件和试用安排。在独立的 Apple 芯片 Mac 上只交付已核对的 DMG 和说明。用系统默认保护检查首次安装。无法启动时记录止步位置，优先处理可信交付。
2. **试点负责人**在取得授权后，请一名未参与开发的人使用两份封存后自备的脱敏材料。独立完成录入、选择图片、保存、退出、再打开、修改、搜索和两种导出。在可用的空白库核对 JSON 恢复。特别记录修正后的系统面板是否可选 CSV 和 JSON。
3. **应用和宿主负责人**使用同一批次和独立临时资料库复跑并发、中断、撤权和回装。分开保存技术回执与[首次试用表](../../desktop/guide/试用记录.html)。出现协助、拒绝或未试步骤时照实记录，不收集个人资料或原报告。
4. **复盘**时先处理首次失败的用户步骤。达到第 60 天条件后，再核对实际工作站派发、用户暂停恢复和受控同步对账。未接通的操作继续明确显示不可用。

## 6. 终局完成判据与滚动维护

### DEL-ACCEPT：逐项证据评审，不给整体虚假百分比

**Owner/依赖**：独立 Astra 技术终审 + 人类维护者发布裁定；依赖所有拟声明 profile 对应交付包，未纳入 profile 的外部边界须明确列出。W=发布 Claim、风险、Evidence 索引、进度及本计划路由；不替代实现 owner。
- [ ] 通用性：独立第三方能定义、开发、安装、运行未预设 Application，无需改内核；非聊天应用、多组件/后台/UI/数据/Driver 能组成完整任务。DEL-ECO 的 pure-code 场景须在模型未配置且不可访问时完成安装、Fast 路径运行、持久化、终止恢复和卸载，并有实际 Evidence，不能用多个依赖 LLM 的应用替代。
- [ ] 系统完整性：身份、能力、执行、资源、通信、状态、生命周期、副作用共用权威；分布式/多设备、数据、多模态桌面、自动和手工控制在声明 profile 内均有正负路径证据。
- [ ] 可交付性：干净三平台宿主安装和升级闭环、独立 SDK/开发文档、用户恢复与可访问性可复现；未发布注册表/未签名宿主包不能以本地构建替代。
- [ ] 长期品质：容量与工作负载分类可测，真实多用户长期运行积累范围明确的 H8；隐私/安全/兼容/可用性/性能/恢复分域审查，反例、残余风险和 unsupported profile 对用户可见。
- [ ] 生态持续性：第三方贡献成为新增能力的实际来源，N-1 升级不需整体重写，认证/吊销/事故与迁移制度运行；第二维护者具备独立接续能力。

### 滚动决策与交接

**每两周演示一件完整工作，集中处理至多两个主要风险。** 遵循[管理节奏](./README.md#11-节奏与看板)，每位实现者同一时间只接一个主要工作包。人手不足时先保证两处反例有独立复核，其他人只做不冲突的准备。上一个周期的失败项优先于新增功能。

| 时点 | 谁做决定 | 必须留下的记录 |
|---|---|---|
| 周期开始 | 集成人与各包负责人 | 核对 HEAD、[阶段进度](./stage-e-progress.md)、[声明](./claims.yaml)、[风险](./risks.yaml)和失败证据。写清本轮用户任务、受测组合、主要风险、前置关系、责任人及独占文件 |
| 周中与周期末 | 实现者演示，另一人复验 | 周中注入一次失败。期末用同一输入重跑正反例。逐包给出通过、返修或受阻，附命令、退出码、版本、原始证据、未测项及下一步 |
| 每四个周期 | 维护者、用户代表和独立评审人 | 复查范围、实际耗时、支持成本与性能基线。用最近四轮验收记录重排下一个 90 天，更新本文与入口。连续两轮受阻就缩小试验、补齐资源或暂停该组合，登记重启条件 |
| 每次发行或事故后 | 发行与试点负责人 | 按版本回查兼容和用户恢复结果。出现越权、不可恢复丢失或无法解释的重复副作用，立即暂停受影响范围，保全记录、隔离或回滚，复现修复并独立复验后再恢复 |

**如何判断在进步。** 第一次实测先建基线，每轮事先固定样本、分母、负载、预算和容许偏差。按平台、版本和环境分组，新旧结果并列。缺少样本记为未测。阈值调整附理由和可比结果，不覆盖失败证据。

- **用户**　用未求助且结果正确的任务数除以全部发起任务数，另列主动取消、失败、求助人数、有效用户日、完成时间 p95 和单次成功成本。录屏和诊断包只保留授权且脱敏的内容。
- **系统**　列出新增超额准入数、拒绝后业务写入数、重复外部执行数、未知结果数和最长未决时间。前三项的受测目标均为零。记录备份恢复实耗时间、实际丢失的版本数和恢复后的摘要差异。
- **生态**　按同一发布窗口报告未改内核就交付的独立应用数、升级后仍完成原业务的冻结包数及各自测试总数。新增用户能力按来源去重，列第三方贡献与总数，附无法归因项。结合具体案例复核 `ROAD-E-001`。

**各项决策分别记录。** W82 按 §4 验收。阶段 E 按[六项退出门禁](./stage-e-progress.md#e55-阶段-e-退出门禁检查表)重审，先补齐门禁 1 的应用独立性与真实执行证据，再由维护者分别裁定退出与长期 SABI 承诺。发行时只声明已测功能，DEL-ACCEPT 另审系统完整性和长期支持。H8 逐项依据真实现场记录评定。试点时长和团队数不自动改变这些状态。

**下轮从这里接手。** 在项目根目录运行 `agentdash oneline`、`agentdash render panel`、`agentdash render graph`。识别已在执行的任务，核实实际命令回执。图若回退到 Git，只作提交历史参考。按 §2 登记具体派发，单一集成人同步阶段记录、[证据索引](./evidence-index.yaml)和必要的声明及风险。规划条目自身不登记为实现证据。

**修订记录**　2026-11-14 首稿，2026-11-16 起逐包执行。2026-12-13 依据主线评审加入 24 个月安排与首轮验收。2026-12-14 登记本机巡检试用介质与下次换人换机条件。改计划时检查链接、依赖无环、写集归属、责任人和阶段边界，保留已有验收记录。
