# 阶段 B 权威进度单

> 2026-12-14 · [B-ARTIFACT 本地报告发现](../evidence/stage-b/b-artifact-008-owned-heads-20261214.md)按应用和所有者分页，跳过空记录与过期记录。授权与使用前复核由宿主负责。原退出记录不变。

> 2026-12-13 · [ROAD-B-004 后续复验](../evidence/stage-b/b-plan-003-cross-plan-window-20261213.md)修复同一计划库的跨计划物化超额、取消竞态与恢复重复计席。常驻驱动已通过万节点正反序对照，采用有界选择。阶段 B 原有退出记录不变。

> 本轮（2026-09-21 第九十二增量·W34-D 退出定案）阶段 B 退出评审收口：维护者审阅退出评审包（[W34-A 六门矩阵](../evidence/stage-b/reviews/w34a-six-gate-matrix.md)：B-002/003/004/006 SATISFIED-WITH-BOUNDARIES、B-001/005 PARTIAL-residuals、无 OPEN 门；P0=0；claims 71/risks 12 全量回填 lint 0）后回复「继续」，按 §6.5.4 保留用户门批准退出——§6 状态翻转 `IN_PROGRESS / NOT EXITED` → `EXITED`。具名 residual 显式移交阶段 C（§6.5.6 清单 17 项，含升级条款 RISK-B-12）；收口 CI [run 35540402321](https://github.com/cty12356541/llmos/actions/runs/35540402321) 四腿全绿。生产量级声明与退出解耦（门原文禁令保持有效）。本增量不改任何能力 Claim 状态；阶段 C 编排另立。

> 本轮（2026-09-21 第九十一增量）W27–W33 全量收官波按 §6.5 派发纪律（2026-09-20 补充）完成——真依赖就绪集跨波晋升、八轮派发约 45 条实现/评审车道、单控制器串行集成。**全仓门：275 测试二进制 / 1536 passed / 0 failed / 20 ignored**（W26 基线 218/1177，净增 57 二进制 359 用例）；fmt/clippy（--all-targets --all-features）双 0；schema check-generated 0；desktop 全量构建 0；三平台 CI/MSRV 全绿：[run 35540402321](https://github.com/cty12356541/llmos/actions/runs/35540402321)（`98e372e`，windows/ubuntu/macos/MSRV 四腿 success；Pages success run `35532408630`）；cfg-off 家族 10 处 Windows 腿修复随 `c46d038`..`98e372e` 六个收尾提交留痕；夜间 scale-probe 自 09-13 起的既有失败（blocking_io_negative 探针）与本波无关、如实登记待专项。**退出门裁定（三份评审记录 [reviews/w31g-road-b004-gates](../evidence/stage-b/reviews/w31g-road-b004-gates.md)、[reviews/w33h-road-b001-b002](../evidence/stage-b/reviews/w33h-road-b001-b002.md)）**：ROAD-B-004 六门 G1–G6 全 SATISFIED-WITH-BOUNDARIES（具名边界随裁定带入）；ROAD-B-001 构造性证明成立、PARTIAL 近收口（差登记 defects 处置）；ROAD-B-002 四维齐（W32-F UI Surface 落地闭合唯一硬缺口）PARTIAL（Windows 实杀等登记项）；ROAD-B-003 六域闭环（[W30-A](../evidence/stage-b/b-task-008c2g-complete-writeset.md) 六域混合写集验收 + W30-C provider 降级/投机 fence）；ROAD-B-005 GUI 全链（W32-A..F + W32-C 四路径 parity 钉死 20 命令家族 + W32-G 四层 inspect，SABI 增至 v1.5）。**架构决定**：[ADR-0017](./adrs/0017-resource-operation-cross-authority-prepare-finalize.md) 定案并实现闭环（Resource 有界 coordinator schema v43 + 三域 worker cycle + G1–G7；Operation verify 半边负门）。**新权威/服务**：nlos-plan（声明面状态权威 v1–v3：G1 不可变 revision 链/G4 resolver/G3 物化门/residency/两层调度器/100K 惰性有界实测）、nlos-driver-mock（provider 面 + 降级/fence）、nlos-notify/nlos-search（X-1 薄层）、desktop/（Tauri 可信壳）、examples/sample-app（第三方全周期）、nlos-package 工具链 + PKG-CONF-001..042 conformance kit。**工程治理**：机器台账 lint 全波拦截 6 次索引漂移（含 reviews/ 子目录 rglob 修正）；4 处 CI 根因修复留痕（Windows cfg dead_code ×2、clippy 1.98 chunks_exact 新 lint、conformance bin required-features 逃过 --all-targets → 本地门升级 --all-features、慢 runner worker 计数器读侧竞态 ×3 有界轮询）；两处纪律违规（amend+force-with-lease 自家坏提交、管道退出码掩盖失败门）在运行时台账留痕。**遗留**：W34 退出评审波（W34-A 证据矩阵/B claims 全量回填/C 未知风险清单 → W34-D 用户门）；slice-k-demo STEP 09d 登记 defect 待处置；release profile 复测与多平台 100K 探针沿各证据登记递延。下一验收门更新为：**W34 阶段 B 退出评审（§6.5.5 五条件逐一满足 → W34-D 维护者明确批准）**。

> 本轮（2026-09-20 第九十增量·工具波登记，不占 stage-B 车道）工具波 T1「dash 插件」完成并推送 `origin/feat/dash-plugin`（tip `38c3910`）：仓库级 Claude Code 项目仪表盘插件（`plugins/dash/`——薄事件 hooks + git 快照 + SDD 台账五态深语义适配；oneline/panel/html+mermaid 渲染、聚焦/单键 watch 交互；设计 [spec](../superpowers/specs/2026-09-13-dash-plugin-design.md)/[plan](../superpowers/plans/2026-09-13-dash-plugin.md) 13 任务 TDD）。实现 `d90cac9`→`595d2a1` 21 提交 + 合流 `feat/dash-plugin-design`（spec §11 调度器二期修订并入；旧 `render_dag.py` 渲染件退役，design 侧 `b81e655` mtime 修复随之作废、留痕）+ main 基线并线（`cee684a`：§6.5 编排 + ADR-0016）+ 波次号改 T（`38c3910`）。验证：插件单测 61/61 OK（`python3 -m unittest discover`）+ CLI oneline/panel 实跑 exit 0。**波次号约定：工具链波次自本增量起用 T 编号（T1=dash 插件；T2 头号议题=调度器，见 spec §11），不占用 §6.5.3 的 W 车道号——W27 仍为六条 stage-B 车道**。dash 分支并入 main 时点未定（工具链改动，不阻塞 §6.5 车道推进）；`feat/dash-plugin-design` 已完全包含于 `feat/dash-plugin`（并入 main 后可删）。本增量不改变 §6.5 编排与 §5 下一验收门。

> 九十修订（同日，补登 2026-09-13 波次转向裁定）：维护者 2026-09-13 晚已裁定 dash 插件与 llmos 无关，抽离为独立公开项目 [cty12356541/claude-dash](https://github.com/cty12356541/claude-dash)（单提交导入 `05e7a68`，spec/plan 权威副本随迁 docs/history）；`feat/dash-plugin` 为**证据分支**（21 提交 `d90cac9..595d2a1` 完整保留），按裁定**不并入 llmos main、不删除**——上段「dash 分支并入 main 时点未定」据此修正为「不合并」；llmos main 保留自有轻量工具（render_dag.py/dag_watch.sh/dag_session.sh/statusline 配置，不迁移），statusline 已于本日切 agentdash CLI（`77ceb18`）。`feat/dash-plugin-design` 携带 llmos 相关改动（`b81e655` render_dag mtime 修复对 main 仍有效、`89c466d`/`062b139`/`77ceb18` statusline/忽略目录 chores、dash spec/plan 历史副本），已于同日经维护者决策合入 main（merge `52ee1c3`；test_render_dag 6/6 绿、render_dag --oneline 实跑 exit 0）——上段「已完全包含于 feat/dash-plugin（并入 main 后可删）」据此作废，该分支合并后已删。波次任务状态本就完整于 `.superpowers/sdd/2026-09-13-dash-plugin/progress.md`（13/13 complete + 终审 + 实机验证战役全绿；gitignored 运行时台账，git 侧此前不可见，本补登即消解）。本日对 feat/dash-plugin 追加的三个收敛提交（`29fc86f`/`420bc7d`/`38c3910`）系在发现该裁定前所做，不改变证据完整性（`595d2a1` 仍可达），分支已推 origin。流程教训登记：**重大裁定不得只存 gitignored 运行时台账**——转向裁定若当日入账，本日的误诊与多余收敛提交可避免。

> 本轮（2026-09-13 第八十九增量）波次 26 四车道 + 集成收尾全部落地（worktree 分支 `feat/unified-recovery-plane`，基线 `1a14ae0`（main）→`2b51d28`，设计定稿 spec 先行提交 `4322a17`（W26-000），三实现车道十提交 + 3 个 chore 集成合并 + 1 个基线 lint 修复；Evidence：[B-TASK-008C2G-UNIFIED-RECOVERY](../evidence/stage-b/b-task-008c2g-unified-recovery.md)）。(1) [W26-000] 统一恢复面设计定稿 spec（commit `4322a17`，`docs/superpowers/specs/2026-09-13-unified-recovery-plane-design.md`，维护者批准方向）：把 ADR-0013 有界收敛半边从「仅 Artifact 自动、Semantic 靠调用方」补齐为两域均自动 + 统一 TaskCommitReceipt 读侧聚合，15 条规范语句（SEM-RECOV-001..007 / UNIFIED-WORKER-001..004 / RECEIPT-UNIFY-001..004）逐条对应实现位置见 Evidence §2。(2) [W26-001] Semantic 恢复台账六提交（`e5203c7` schema v42 表组（`task_semantic_recovery` + due 索引 + `task_semantic_recovery_alert_receipts` + 双不可变触发器，逐列镜像 Artifact v8/v9）→ `3ffa7e7` 迁移事务化并补部分态守卫（审查裁定 Important-1 修复环；Ruling R6/R6a：`BEGIN IMMEDIATE` 包裹 + 5 命名部件计数守卫，部分态返回 `CorruptRecord`）→ `43e3128` 台账 CAS 记录与回读（`expected_total_failures` CAS 无双记）→ `dfb9fc3` 到期扫描/resume/汇总 + 无台账重扫 → `49fd9b4` 告警面 + finalize 置 `Resolved`（三个 finalize 成功事务内接线，失败路径零台账写）+ 台账自愈 → `b07c8fa` F1–F4 故障注入矩阵）：定向门 semantic_recovery_schema 2 + semantic_recovery_ledger 9 + semantic_recovery_fault_matrix 5 全过（kill-9 中断事务/commit 后崩溃/IoErr/静默丢写四行全 PASS、零缺陷、每行 `integrity_check` ok）；`nlos-task` 41 test targets 全 ok 零回归。(3) [W26-002] worker 双域三提交（`60517bb` `durable_cycle` 拆分 artifact/semantic 半轮 + 按域健康（9 个 `RecoveryWorkerHealth` 新字段，既有 43 测试逐位不变）→ `467a213` nlos-system-control 6 处穷举字面量机械适配（Ruling R5 写集扩展，行为中性）→ `7360698` semantic 域真接线 + 域故障隔离）：`start_with_semantic_authority` 增量入口（旧 `start` 委托 `None`，semantic 半轮按构造静默），单轮线性「扫描→converge→失败记台账→退避→gauge」；`TaskStoreError` = infra 走域退避、`CoordinatorError` = 计划级进台账；单域故障位粘滞不牵连另一域，阈值沿用单一 `failure_threshold` 按域独立累计；定向门 unified_worker_dual_domain 7/7（核心 `worker_converges_pending_semantic_plan_without_caller` 无 caller 重启收敛唯一终态；一域 Faulted 后另一域继续收敛；混合 infra/plan 失败预算分离）、coordinator 50/50 + system-control 59/59 零回归。(4) [W26-003] 统一 TaskCommitReceipt（commit `4cfb91b`）：`receipt.rs` 五变体穷举 enum（Plain/Artifact/Semantic/Resource/SemanticResource）+ `commit_receipt_digest()` SHA-256 canonical 确定性摘要（公式文档钉死、变体扩展必须同步），纯读侧聚合零持久化零新表、既有 receipt 写入路径不动；定向门 unified_task_commit_receipt 4/4，`nlos-task` 39 targets 零回归。(5) [W26-004] 集成收尾（本提交）：三车道 3 个 chore 合并零冲突（`7ccbc43` 屏障 1 / `7aa4c4c`+`9333784` 屏障 2）→ 全仓门 `cargo test --workspace --no-fail-fast` **218 测试二进制 1177 passed / 0 failed / 11 ignored**（W25 基线 213/1122/11，+5 二进制恰为 5 个新套件共 27 项新测试，零 flaky）、fmt 0、clippy 0（唯一 error `effect.rs:1372` doc_markdown 经基线字节级验证为 `1a14ae0` 既有非 W26 引入，一词 backticks 修复 `2b51d28`）；spec 状态行补「已实现 + Evidence 指针」。已知限制如实登记：单机本地 SQLite/VFS H3（kill-9 页缓存存活非断电）；两台账退避分布不对称（artifact per-plan jitter vs semantic 纯函数）与 escalation 阈值不对称（artifact 走 `config.failure_threshold` vs semantic 固定 8）已在 worker.rs 注释与测试钉死；health 面观测裂隙（Semantic 失败显示为 Coordinator、semantic 条目 `plan_id=None`、故障位置位后计数冻结在阈值）；统一 receipt 不改变持久化事实，complete TaskWriteSet 不因本波次晋升；deferred minors（resume 不重读 plan 终态可留惰性孤儿 Retrying 行、部分态守卫按表名计数、NotFound 混杂、嵌套 receipt 翻转敏感性未测、故障 fixture ~215 行双份维护）见 Evidence §6。议题 35 未启动；CI 待 push 后触发；本增量未 push（控制器统一收尾）。终审补登（同日，W26 修复波）：semantic 域对 system-control 运维面不可见——metrics 全为 `nlos_artifact_recovery_*`、Acknowledge 走 artifact 命令、CLI 无 semantic 通道，`Escalated` 后的人工 resume 无任何 metric/IPC/CLI 通道可达，worker 的 9 个 semantic health 字段在生产消费方中被丢弃；接线（SABI 契约扩展 + 三语言 conformance）登记为 W27 首选车道（Evidence §6）。

> 本轮（2026-09-12 第八十八增量）波次 25 四车道 + 集成收尾全部 canonical 落地（worktree 分支 `feat/runtime-fiber-lifecycle-reaping`，基线 `b6e15c6`（PR #19 合并后 main）→`96de833`，设计定稿 spec 先行提交 `43dcf86`，四车道五提交）。(1) [W25-000] fiber/scopes 生命周期回收设计定稿 spec（commit `43dcf86`，`docs/superpowers/specs/2026-09-12-fiber-lifecycle-reaping-design.md`，维护者批准方向）：join 一次性消费、detach 声明回收、FIFO 墓碑环窗口内保留防重、scope 按 id 索引修 O(N²)、orphan 缓冲上界；§3 内存账（稳态总上界 ~10MB 量级、配置可调）。(2) [W25-001] fiber 记录 join 即回收与有界墓碑环（commit `1c28bcc`）+ [W25-001R] FiberReaped 外延错误文档与钉死测试（commit `78e1338`，审查裁定 Important-1 修复环）：三回收点全落既有 terminal 锁临界区（join 消费、detach 已终态、detach 未终态标记 `reap_on_terminal` 终态转换回收），新增锁边仅 terminal→registry 且 registry 为叶子无环；`TerminalOutcome::Consumed` 封闭并发双 joiner 至多一次消费；`FiberRegistry`（map+墓碑环同锁）使 spawn「活记录或墓碑命中」检查与 reap 原子互斥无 TOCTOU；契约层 `nlos-runtime` 新增 `RuntimeError::FiberReaped{fiber_id,generation}`（Display 穷举）并把 join/detach/spawn 契约文档改一次性消费+墓碑窗口语义；墓碑 FIFO 环默认 65_536、满则挤出、容量 0=纯消费无窗口（零容量下重 join 退化为 InvalidGeneration——FiberReaped 需墓碑命中，测试期许修正记档）；新套件 lifecycle_reap 6 用例先红后绿；兼容更新 6 处 join 重放断言（含 2 改名）+ 19 文件 config 字面量机械适配，cancel_late_callback_matrix 场景 5 零改动保持绿（防重由活记录承担，墓碑环只在记录被消费后接管窗口）；R1 补齐 lib.rs×5/wake/channel_wait/snapshot/replay 的 # Errors 文档与 durable 侧 API 外延清单 + 3 条钉死测试；runtime 双 crate 定向门 101 passed / 0 failed / 8 ignored。(3) [W25-002] scope 注册表按 id 索引与引用计数回收（commit `d1425c4`）：`ScopeRegistry`（map + `by_id` 二级索引 + 墓碑环同锁），`scope_for` 持锁线性 `any()` 扫描 → O(1) 索引查询（修 O(N²)）；引用计数 = 未回收 fiber 记录数 + 在途准入份（失败准入在 fibers 临界区外归还，fibers↔scopes 两锁从不嵌套）；三回收点统一经 `Inner::reap_fiber` 恰一次递减；归零移除条目+入 scope 墓碑环（默认 65_536）；墓碑口径经审查裁定：环内存 `(id,generation)`、窗口内同 id 异代拒（维持既有 InvalidGeneration）、被回收 `(id,generation)` 本身可立即重建新实例、FIFO 挤出/容量 0 放行——已取消 scope 的 cancelled 态不随墓碑存活（有界内存显式代价）；新增 `registered_scopes()` 观测 + 6 条 scope 用例；定向门 107 passed / 0 failed / 8 ignored。(4) [W25-003] orphaned channel_waits 上界与健康计数（commit `96de833`）：`orphan_buffer_capacity` 默认 1_024，deliver 早期投递分支在既有 channel_waits 锁同一临界区内钳制、`VecDeque<WaitId>` 伴随 FIFO 队列丢最老（HashMap 迭代序不定需真 FIFO；队列不变式：队列内 id 必有存活孤儿条目，挤出即真最老）；fiber 绑定等待不受界（ORPHAN-002，随终态 purge 天然受准入上界约束）；`RuntimeHealth::orphan_buffer_dropped_total` 单调计数器（AtomicU64 无锁读，shutdown 清空条目不动计数）+ `TokioRuntimeAdapter::health()` 新增（适配器此前无 health 通道）；容量 0=纯拒绝（投递仍成功、`DeliveryReport.buffered` 仍计数、丢弃另计 health——口径两处 doc 写明并钉死测试）；lifecycle_reap 追加 3 用例（18/18）。(5) [W25-004] 集成收尾（本提交）：Windows 实机全仓门 `cargo test --workspace --no-fail-fast` 两轮——首轮 213 测试二进制 1121 passed / 1 failed / 11 ignored（唯一失败 `activation_meter::operation_wait_accumulates_external_wait_not_active_cpu` 为 10s 状态轮询在 212+ 二进制并行负载下饥饿超时；隔离复跑 5/5 绿各 0.20s、复跑轮全绿不可复现，与 W24 登记 effect_fault_injection 环境性 flake 同型记档）、复跑轮 213 二进制 **1122 passed / 0 failed / 11 ignored**（对 W24 基线 1104：+1 测试二进制 lifecycle_reap、+18 测试）；`cargo fmt --check` FMT_EXIT=0、`cargo clippy --workspace --all-targets -- -D warnings` CLIPPY_EXIT=0（双 0）；`b-runtime-002` §6.1「终态占位」表述追加 §6.15 登记性说明（历史原文不删：占位由永久改为有界窗口，窗口内语义与原文逐字一致，场景 5 测试零改动保持绿）。已知限制如实登记：join 从可无限重放改为一次性消费（生产代码无多 join 调用方，审查证实）；durable 侧 API 对已回收句柄 fail-closed 报 `FiberReaped`——外延清单：`snapshot_handler_entry`/`resume_from_snapshot`/`gc_handler_entry_snapshot`/`resume_binding`（`ChannelWaitError::Runtime(FiberReaped)`）、`wait_for_channel`/`rearm_channel_waits`/`wait_for_operation`/`inspect_lifecycle_phase`/`begin|resume_backpressure_wait`/`begin|resume_suspended`/`inspect`/`activation_usage`（`RuntimeError::FiberReaped`），均在触碰 durable 侧之前失败、零持久化副作用，仍注册的终态 fiber 行为不变；契约层 `inspect`/`activation_usage` trait 文档仍只列 InvalidGeneration（对回收型 adapter 非穷举，留后续）；墓碑默认 65_536/65_536/1_024（`TokioRuntimeConfig` 三新字段，0=零容量环纯消费语义）；scope cancelled 态不越墓碑窗口存活；fiber/scope 墓碑 `tombstoned`/环 `contains` 为环上线性扫描 O(容量)（spec 规定 VecDeque 形态取舍）；scope acquire-失败-释放循环可累积重复墓碑条目（有界无害）；`by_id` Vec≤1 首代不变式无 debug_assert 钉死；spec §3 内存账为设计目标兑现（稳态上界 ~10MB 量级配置可调），未跑 100K 级实测内存探针；join_fiber 异步化（RT-A2）留后续波次；join/detach 回收后该 fiber 的 metering 从 `inspect_lifecycle_meter_aggregate` 聚合中消失（聚合总量可因回收下降）；`gc_handler_entry_snapshot` 须先于 join/detach 调用，否则 durable 快照行滞留（fail-closed 方向，树内无此调用序）。议题 35 未启动；CI 未在本增量复跑；本增量未 push。

> 本轮（2026-09-12 第八十七增量）波次 24 四车道 + 集成收尾全部 canonical 落地（worktree 分支 `w24`，fix 基线 `2f0b29d`（PR #18 合并后 main）→`9eacc4e`）。(1) [W24-001] nlos-takeover-control 租约获取全量迁移至时钟锚定入口（commit `14e8128`，兑现第八十六增量登记的「时钟锚定入口零生产接线」欠账）：crate 内全部 6 个 `acquire_authority_lease` 调用点迁移至 `acquire_authority_lease_anchored`（3 文件各 2 处，未锚定入口词边界 grep 零命中）；wall 来源按决策树逐点——tests/authenticated_ipc.rs（2 处）经 fixture 既有 `AuthorityClock` `inspect_wall()` 读 durable wall 高水位（时钟权威路径），conformance bin 与 takeover_control.rs 测试（各 2 处）无时钟句柄传 `SystemTime::now()` 观测值（行内/doc 注释注明 bin/test 层观测非权威时钟，不可表示读数 0 = fail-closed）；既有断言全部保留原语义（诚实观测下 min 判定与原判定一致）；takeover-control 定向门 9 passed / 0 failed。(2) [W24-002] nlos-task 补 W23 停放的三条边界与次序钉死测试（commit `69ace55`）：effect_lease_fence 钉「过期未接管租约按 Expired 拒绝而非 Fenced」、lease_clock_trust 钉「锚定边界等值判死可接管」（expires<=now 即死、相等可接管，直钉 src `>` 运算语义；分诊裁定计划括注『200==200 不接管』为计划笔误）、permit_expiry 钉「permit TTL 拒绝优先于过期租约围栏」；nlos-task 38 测试二进制独立复验 298 passed / 0 failed + clippy 双 0。(3) [W24-003] 三处语义注释补强（commit `49cfe38`+`2d25510`，纯注释零行为改动）：runtime-tokio spawn 关闭门（门只消确定性 panic/静默死记录向量，与并发执行中的 shutdown() 竞态时 spawn 仍可能返回 Ok）、nlos-task lease.rs 零锚定 Observed(0) 分支（真死租约+同 holder 由 legacy takeover(term+1) 变为 renew（term 不进位仅 lease_epoch+1），fencing token 派生仍绑定 lease_epoch 照常轮换）、effect.rs 铸造路径 TK-B1 门（PermitExpired 载荷 permit_id 为确定性预派生 id、拒绝不落盘仅诊断用）。(4) [W24-004] nlos-capability 无签名 TCB 入口收敛为强制签名（commit `9eacc4e`）：删除 deprecated 无签名 `issue_root`/`delegate`/`revoke`（ADR-0010 签名版 `*_signed` 为唯一入口、签名必填），`verify_command_signature`/`require_signed_by` 去 Option 化并删除 None 直通分支——签名验证成为全部命令路径的强制前置门；nlos-capability/nlos-semantic 共 10 个测试文件迁移至签名版入口（capability 36→33、semantic 35 不变），净删 3 个 signed↔unsigned 双向 replay 等价测试（测试主体随无签名入口消失，缺签名已成编译错误、强于运行时拒绝；底层不变量「replay 永不复验签」仍由 `replay_does_not_reverify_signature_after_key_revocation` 钉死）；全仓旧入口 grep 0 残留；capability 33 passed / semantic 35 passed / clippy 双 0。(5) [W24-005] 集成收尾（本提交）：Windows 实机全仓门 `cargo test --workspace --no-fail-fast` 212 测试二进制 1104 passed / 0 failed / 11 ignored；`cargo fmt --check` FMT_EXIT=0、`cargo clippy --workspace --all-targets -- -D warnings` CLIPPY_EXIT=0（双 0）；§3/§6 评估：W24 四车道均为存量前缀上的纯修复+测试+文档，无新工作包前缀、无状态语义迁移，按第八十六增量先例维持纯追加（评估结论登记于本行）。已知限制如实登记：TS/Py conformance 未跑（buf 未装，node v24.19.0 在位但套件未执行）；unix+feature 门控的 tests/authenticated_ipc.rs 变更在 Windows 编译为空（逐行核对通过），靠 CI unix 侧编译/执行验证；capability 双向等价测试净删 3 个（如上说明）；ADR-0011 时钟版验签迁移（identity 侧 `verify_capability_command_signature_at_clock` 已在，capability 入口仍用 caller-supplied time 旧变、identity 文档自述迁移窗口内保留）与 capa 占位主体/自报时间全量切换留后续波次（W25 安全面第二批）；effect_fault_injection.rs 全量并行下偶发 1 次失败为既有环境性（隔离复跑 5/5 绿 + 全量复跑 4 次全绿未能复现，记档供 CI flake 参考）。议题 35 未启动；CI 未在本增量复跑；本增量未 push。

> 本轮（2026-09-12 第八十六增量）波次 23 五修复车道 + 集成收尾全部 canonical 落地（worktree 分支 `w23-fixes`，fix 基线 `1083f1d`→`436228e`）。(1) [W23-001] nlos-process 平台条件收敛 `pid_map` 字段消除 Windows workspace clippy dead_code（commit `7c08586`）：两 platform kill adapter 字段各加 `#[cfg(unix)]`/`#[cfg(windows)]`、构造器签名跨平台不变、删除非读取平台假读占位；platform_kill 7 passed（Windows 实测，含新增跨平台两用例）；Linux 侧代码审查级确认、以 ubuntu CI 为准。(2) [W23-002] nlos-runtime-tokio spawn/join 跨 shutdown 窗口 fail-closed（commit `a644c80`）：`spawn_fiber` 顶部 shutdown 门 typed 返回 `RuntimeError::ShuttingDown`（消 panic 向量），`join` 改 fail-closed 循环 + `shutdown()` 持 terminal 锁 notify 唤醒 parked joiner（消永久挂死），终态 join 幂等优先于标志；新增 `shutdown_semantics` 3 测试；runtime-tokio 独立复验 92 passed / 0 failed / 8 ignored。(3) [W23-003] nlos-task `EffectPermit.valid_until_ms` TTL 执行（commit `d1a2aae`）：铸造（`requested_at_ms`）与派发（`dispatched_at_ms`）两入口过期（严格大于）typed 拒绝 `PermitExpired`，零部分状态、拒绝不落盘稳定重算，幂等重放分支优先级不变，`NoEffectReason::ExpiredBeforeDispatch` 既有语义保留；新增 `permit_expiry` 4 测试；nlos-task 独立复验 287 passed / 0 failed / 2 ignored。(4) [W23-004] nlos-task 效果面五个写路径接入 authority lease 围栏（commit `686832d`）：`validate_permit_authority_lease` 仅提 `pub(crate)` 语义零改动，mint/dispatch/outcome/no-effect/fiber 注册五入口各加 `*_with_authority_lease` 梯级（原公共签名一字不改，无租约绑定 permit 直通不扩大围栏），重放分支与 W23-003 TTL 优先级钉死；新增 `effect_lease_fence` 4 测试；nlos-task 37 测试二进制 0 failed。(5) [W23-005] nlos-task authority lease 接管判定新增时钟权威锚定入口（commit `436228e`）：`acquire_authority_lease_anchored(request, clock_wall_ms)` 以 `min(自报 requested_at_ms, wall)` 判活（自报时间只能更活不能更死）、`wall=0` fail-closed 拒绝接管；存量入口原签名原语义逐字保留；新增 `lease_clock_trust` 4 测试（红→绿）；nlos-task 38 测试二进制 0 failed。(6) [W23-006] 集成收尾（本提交）：Windows 实机全仓门 `cargo test --workspace --no-fail-fast` 212 测试二进制 1104 passed / 0 failed / 11 ignored；`cargo fmt --check` FMT_EXIT=0、`cargo clippy --workspace --all-targets -- -D warnings` CLIPPY_EXIT=0；CLAUDE.md 项目约定速查（Git 工作法，权威仍为 AGENTS.md 与渐进式披露规范）收录入库。已知限制如实登记：时钟锚定入口零生产接线——nlos-takeover-control 6 个调用点仍走未锚定存量入口（迁移 + 真实时钟取 wall 转 W24 车道）；`EffectPermitAuthorities` 结构束无 lease 槽（纯租约梯级已可覆盖，将来「租约 + owner 复验」组合可仿 `FinalizeSpec.authority_lease` 加槽）；W23-003 三个 deferred minor（铸造路径错误载荷的 permit_id 为预派生未落盘 id、派发入口 TTL 检查先于 token 校验、valid_until/observed 双负值角落——均已文档化取舍）。各车道以隔离 worktree 实跑定向验证门；议题 35 未启动；CI 未在本增量复跑；本增量未 push（7c08586 已先行推送 PR #17 分支，其余提交待合并窗口同步）。

> 本轮（2026-09-11 第八十五增量）波次 22 六车道全部 canonical 落地（base `d039cd0`；W22-R 车道超时报告后自行恢复提交 `43d4014`，其 nlos-task 依赖修补由收尾 integrator 补齐 `5c9d9dd`）。(1) [W22-001] ROAD-B-001 Slice K install 自动 orphan GC 前缀（commit `048d9ab`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §14）：install 入口默认先行 install-scoped GC pass（独立幂等 key 21/22，与手动 GC 19/20 不别名），`AutoOrphanGc` 显式旁路；`cargo test -p nlos-slice-k` → 15 passed。(2) [W22-004] ROAD-B-004 `max_task_nodes` admission gate 前缀（commit `e6ec3ef`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §11）：`register_task` 净新增路径事务内 consult `ScaleProfile::admits_task_nodes`（inclusive），同 generation 幂等 replay 绕过；100K probe 改绑 `TASK_PROFILE_100K`；scale_profile 13 passed + pressure 11 passed。(3) [W22-005] ROAD-B-005 NL inspect 同义词 `task status`/`任务状态`/`任务 状态` + `resource status`/`资源状态`/`资源 状态`（commit `e09ff64`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W22-005）：零新 ControlCommand 变体，NL↔直接构造 receipt 逐字节相等；`cargo test -p nlos-system-control` → 59 passed。(4) [W22-006] ROAD-B-006 `LifecycleMeterAggregate` OpenMetrics 文本 exposition 最小前缀（commit `f81e57f`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.14）：纯函数 `to_open_metrics_text()` 三指标（counter×2+gauge）、零新依赖、无 scrape/auth（prefix 如实登记）；runtime-tokio 55 passed。(5) [W22-P] ROAD-B-006 supervisor pid 注册表最小前缀（commit `a1da2e0`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §10）：`SupervisorPidRegistry`（同代次同 pid 幂等重放、同代次异 pid `OsPidRebind` 拒绝、严格新代次显式 supersede、旧代次 stale fail-closed；`pid_map()` 直喂两 kill adapter）；`cargo test -p nlos-process` → 35 passed。(6) [W22-R] B-RESOURCE Reservation 多维 demand 谓词最小前缀（commit `43d4014`，[B-RESOURCE-001](../evidence/stage-b/b-resource-001-driver-reservation-binding-authority.md) §W22-R）：`ResourceDemand` 固定三维（cpu_shares/memory_mib/io_weight）binding 时逐维 fail-closed，schema v5→v6 幂等迁移、零值=旧单维兼容档；nlos-resource 35 passed（+5 demand_admission）。收尾：nlos-task 5 测试文件构造点补 `ResourceDemand::default()`（`5c9d9dd`，44 passed 复验）；全仓 `cargo check --workspace --all-targets` 零错误。多车道共享 target 锁竞争，各车道以独立 `CARGO_TARGET_DIR`/隔离 worktree 实跑验证门并如实登记；W22-004 满形 `--all-targets` 门当时被 W22-R 未提交字段阻塞（scoped 门全绿，evidence 如实登记）。议题 35 未启动；CI 未在本增量复跑；本增量未 push。

> 本轮（2026-09-10 第八十四增量）波次 21 六车道全部 canonical 落地（S/002/004/005 四车道子 Agent 已提交，P/006 两车道工作区遗留由收尾 integrator 复验后提交 `1a8baea`/`ba9e3c9`）。(1) [W21-S] B-SEMANTIC-008 TrustView retraction 观察（commit `43a95f3`，[B-SEMANTIC-008](../evidence/stage-b/b-semantic-008-trust-view.md)）：`TrustViewSnapshot` 暴露 `retracted`/`retraction`，append-only 读路径、无 schema 变更、不推导 Gate disposition；`cargo test -p nlos-semantic` → 35 passed。(2) [W21-002] ROAD-B-002 Slice K 双 process binding inspect 读回（commit `10719a3`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §13）：同 package 双 binding 登记稳定排序聚合读回；`cargo test -p nlos-slice-k` → 13 passed。(3) [W21-004] ROAD-B-004 reclaim execution outcome 最小前缀（commit `c83c6c2`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §10）：`WorkingSetReclaimOutcome` 仅 `PermitDecision::Issued` 填充读回，replay/denied/conflict 均为 `None`；scale_profile 10 passed + pressure 10 passed + clippy PASS。(4) [W21-005] ROAD-B-005 NL inspect 同义词 `health status`/`健康状态`/`健康 状态`（commit `76cf285`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W21-005）：NL 与直接构造 receipt 逐字节相等；`cargo test -p nlos-system-control` → 59 passed。(5) [W21-P] ROAD-B-006 Windows platform kill adapter 前缀（commit `1a8baea`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §9）：`WindowsPlatformKillAdapter` 经 `taskkill /F /T`（workspace forbid unsafe），非 Windows cfg stub；`cargo test -p nlos-process` → 25 passed。(6) [W21-006] ROAD-B-006 lifecycle meter aggregate inspect 前缀（commit `ba9e3c9`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.12）：`LifecycleMeterAggregate` O(n) 聚合 + 10K/100K 探针联动；meter_aggregate 2 passed + lifecycle_phase 4 passed + clippy exit 0。收尾复验修正：W21-006 车道初记 lifecycle 名过滤 8/8 系误记，实测 2 passed / 2 ignored（evidence §6.12.1 已改）；车道新增 hunk 3 处 fmt 违规已修复，`activation_meter_scale.rs:142` 与 `lifecycle_scale.rs:72` 先在漂移非车道写集、保留登记。工作区遗留 `crates/nlos-identity/src/*.w11s-bak` 与 `llm-proxy/`（内含硬编码密钥，绝不入库）已本地 exclude。议题 35 未启动。收尾全仓门复跑（2026-09-10，macOS arm64）：rustfmt 1.9.0 stable 对历史车道代码 34 处版本敏感换行漂移经 `cargo fmt --all` 机械重排（16 文件，无 token 变更）+ 2 处 `too_many_lines` 按仓库惯例补 allow（commit `e75679a`）后，`cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 全绿；全仓测试两段 388 + 703 passed / 0 failed / 11 ignored（第二段含 nlos-runtime-tokio 完整重跑；fmt 后 14 crate 复跑语义验证 + 其余 4 crate `cargo check`）。已知问题如实登记：`activation_meter::compute_fiber_records_active_cpu_against_elapsed_wall` 存在 active_cpu>elapsed_wall 终态竞态（[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.13，W14-M 先在、非 W21 引入，根因待修）。已 push `e75679a`→`origin/main`。同日收口：§6.13 根因修复（commit `c84c91a`，§6.13.1）——`finish_terminal` 以同临界区同时间戳闭合 `elapsed_wall`+`finalize`，压力回归旧代码 6/6 红 → 新代码 10/10 绿，runtime-tokio 55 passed / 0 failed。

> 本轮（2026-09-09 第八十三增量）波次 20 六车道全部 canonical 落地 push `c4567c2`→`origin/main`。(1) [W20-004] ROAD-B-004 working-set reclaim **执行**最小前缀（commit `dfdf6b0`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §9）：issued permit + advisory 时规划 `RebuildableCache` 首 phase `WorkingSetReclaimExecution`；`cargo test -p nlos-task --test scale_profile` → 8 passed。(2) [W20-006] ROAD-B-006 lifecycle backpressure/suspended **100K** ignore 探针（commit `aa71d6c`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.11）：`lifecycle_scale --include-ignored` 2 passed ~1.2s（macOS arm64，rss≈156MB，threads=4）。(3) [W20-P] ROAD-B-006 POSIX platform kill 真实 OS 最小前缀（commit `207ddd2`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §8）：`PosixPlatformKillAdapter` 注入 ProcessId→pid 映射 + SIGTERM/ESRCH→AlreadyTerminated；`cargo test -p nlos-process` → 23 passed。(4) [W20-002] ROAD-B-002 Slice K 全链 registration inspect 接线（commit `689d557`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §12）：`end_to_end` happy chain 断言 background_tasks/process_bindings；`cargo test -p nlos-slice-k` → 12 passed。(5) [W20-005] ROAD-B-005 NL inspect 同义词 `检查健康`/`检查 健康`（commit `c4567c2`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W20-005）：`cargo test -p nlos-system-control` 全 crate 绿。(6) [W20-I] B-IDENTITY trusted-local session count 读回（commit `46286e5`+`d896225`，[B-IDENTITY-004](../evidence/stage-b/b-identity-004-session-ingress.md) §5）：`count_trusted_local_sessions()`；`cargo test -p nlos-identity` → 25 passed。W20-005 子 Agent 超时后部分 commit 已由 `c4567c2` 救回；W20-I 误暂存 `.w11s-bak` 已由 `d896225` 自 index 移除（不得冒充 canonical 产物）。议题 35 未启动；CI/workspace 全仓门未在本增量复跑。

> 本轮（2026-09-08 第八十二增量）波次 19 五车道 + W19-PATCH 全部 canonical 落地 push `3c12370`→`origin/main`。(0) [W19-PATCH] W18-006 10K 编排者收尾复跑 + 100K activation-meter `--include-ignored` 实跑登记（commit `2236e26` + evidence §6.9.4 追加，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md)）：10K 1 passed ~12.6s；100K 1 passed ~13.4s（macOS arm64，threads=4，rss≈203MB）。(1) [W19-001] ROAD-B-001 `CompatibilityWindow::SameMinor` PKG-UPDATE 前缀（commit `82e4eb7`，[B-APPLICATION-002](../evidence/stage-b/b-application-002-update.md) §8）：pre-mutation major+minor fail-closed + replay bypass；`cargo test -p nlos-application --test application_authority update_compat` → 6 passed。(2) [W19-006] ROAD-B-006 lifecycle backpressure/suspended 10K ignore 探针（commit `8425be7`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.10）：`lifecycle_scale` `--include-ignored` 1 passed ~0.23s。(3) [W19-004] ROAD-B-004 working-set reclaim advisory 执行前缀（commit `1b41afb`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §8）：`WorkingSetReclaimAdvisory` on issued permit + `inspect_working_set_pressure`；`cargo test -p nlos-task --test scale_profile` → 6 passed。(4) [W19-P] ROAD-B-006 platform kill `AlreadyTerminated` + inspect 读回（commit `0ca7251`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §7）：`cargo test -p nlos-process` → 22 passed。(5) [W19-005] ROAD-B-005 NL inspect 同义词 `查看 健康`（commit `3c12370`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W19-005）：`cargo test -p nlos-system-control` 全 crate 绿。W19-P/W19-004/W19-005 子 Agent 首轮未提交，编排者验证后三车道自行 commit+push 救回。议题 35 未启动；CI/workspace 全仓门未在本增量复跑。

> 本轮（2026-09-07 第八十一增量）波次 18 收尾员救回最后两车道 canonical 落地 push `69aab73`→`origin/main`。(1) [W18-001] ROAD-B-001 `[PKG-UPDATE-001]` compatibility window 最小前缀（commit `69aab73`，[B-APPLICATION-002](../evidence/stage-b/b-application-002-update.md) §7）：`CompatibilityWindow::SameMajor` pre-mutation fail-closed + idempotent replay bypass；收尾员 `cargo test -p nlos-application --test application_authority update_compat` → 3 passed、`--lib compatibility_window` → 1 passed。(2) [W18-004] ROAD-B-004 working-set admission gate 最小前缀（commit `7e01ce7`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §7）：net-new permit consult `ScaleProfile::max_active_working_set` + replay bypass；`cargo test -p nlos-task --test scale_profile working_set_admission` → 3 passed。波次 18 六车道 + W18-R 全部 canonical；议题 35 未启动；CI/workspace 全仓门未在本增量复跑。

> 本轮（2026-09-07 第八十增量）波次 18 收尾员续收：第七十九增量后三车道 canonical 落地 push `4849cd3`→`origin/main`。(1) [W18-002] ROAD-B-002 Slice K background task + process binding inspect 接线（commit `4849cd3`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §11）：demo + `application_registrations` 2 passed；收尾员 `cargo test -p nlos-slice-k` → 10 passed / 0 failed。(2) [W18-005] B-CONTROL NL 同义词扩展（commit `ee7363a`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W18-005）：六命令 EN/ZH 变体 fail-closed；收尾员 `cargo test -p nlos-system-control` 全 crate 绿。(3) [W18-006] ROAD-B-006 Activation meter 10K ignore 探针实跑登记（commit `a82cd5b`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.9.3）：evidence 登记 macOS arm64 `--include-ignored` 1 passed；100K tier 未跑、收尾员未复跑 10K。**仍中止**（无 canonical commit）：[W18-001] PKG-UPDATE compatibility window（`nlos-application` 编译失败：`pack_package_version` const `u64::from`）；[W18-004] working-set admission gate（候选写集未提交）。议题 35 未启动；CI/workspace 全仓门未在本增量复跑。

> 本轮（2026-09-07 第七十九增量）波次 18 编排 resume 无进展中止、收尾员串行验收：[W18-R] B-RESOURCE cost-receipt 零 consumption 闭合边界 canonical 落地（commit `8b32d82`，[B-RESOURCE-006](../evidence/stage-b/b-resource-006-cost-receipt-aggregate.md) §6）；`cargo test -p nlos-resource` → 30 passed / 0 failed；push `8b32d82`→`origin/main`。补记波次 17 遗漏：[W17-006] 探针 race-free 修复（commit `8d98b78`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.9 追加）。W18-002/W18-005/W18-006 见第八十增量。

> 本轮（2026-09-06 第七十八增量）波次 17 收尾 integrator：补交 [W17-006] ROAD-B-006 Activation meter 规模探针骨架（commit `24001d0`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.9）：10K quick + 100K full 两档 `#[ignore]` 探针编译入库；`cargo test -p nlos-runtime-tokio` → 79 passed / 6 ignored；10K/100K `--include-ignored` 实跑、背压/挂起维 100K 规模验证、CI/workspace 全仓门未在本增量复跑。race-free 修复见第七十九增量 `8d98b78`。第七十七增量其余车道状态不变。

> 本轮（2026-09-06 第七十七增量）波次 17 部分车道 canonical 落地（编排/resume 中止后收尾员串行提交 push `daafa75`）。(1) [W17-004] ROAD-B-004 pressure/reclaim 声明式骨架（commit `8c73def`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md) §6）：`WorkingSetPressure`/`ReclaimPolicy` 谓词；未强制 admission。(2) [W17-002] ROAD-B-002 多 Process binding 登记（commit `8c6dd00`/`4313a2e`，[B-APPLICATION-006](../evidence/stage-b/b-application-006-process-binding.md)）。(3) [W17-005] B-CONTROL InspectTask socket parity + InspectResource NL/CLI（commit `b75d8c5`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W17-005）。(4) [W17-P] B-PROCESS platform kill 合同层最小前缀（commit `89b14a5`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §6）：stub adapter + 3 测试；真实 OS kill 未做。(5) [W17-001] ROAD-B-001 Slice K uninstall 后显式 orphan GC（commit `daafa75`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §10）。(6) [W17-006] Activation meter 100K 规模探针——见第七十八增量 `24001d0`；探针未实跑，不得冒充 DONE。(7) 议题 35 TaskPlan 声明面——波次 17 未启动。已落地五车道定向测试通过；clippy/fmt/CI/workspace 全仓门未在本增量后复跑。

> 本轮（2026-09-05 第七十六增量）波次 16 七车道全部 canonical 落地（W16-001/W16-002 子 Agent 首提交 lib 不完整，编排者救回 `e709753`/`7225313`；W16-005 子 Agent 未 push，编排者提交 `e40de48`+clippy 修复）。(1) [W16-004] ROAD-B-004 `TASK_PROFILE_100K` 常量 + `#[ignore]` 100K 注册探针（commit `1affa6b`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md)）。(2) [W16-I] B-IDENTITY trusted-local session ingress（commit `281871d`，[B-IDENTITY-004](../evidence/stage-b/b-identity-004-session-ingress.md)）。(3) [W16-P] B-PROCESS 批量 cancel 传播（commit `520cfce`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §5）：`propagate_cancel_to_fibers` + terminal/crash 联动；3 新测试；仍为 PARTIAL_PASS（runtime 批量 cancel、platform kill 未做）。(4) [W16-006] ROAD-B-006 `backpressure_wait`/`suspended` 生命周期 + 分维 metering（commit `2332ce7`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.8）：`lifecycle_phase` 4 passed。(5) [W16-001] ROAD-B-001 运行中 Task 拒绝 uninstall/rollback（commit `e709753`，[B-APPLICATION-003](../evidence/stage-b/b-application-003-uninstall.md) §W16-001）：`ActiveTaskActivityProbe` + gated API。(6) [W16-002] ROAD-B-002 后台 Task 登记（commit `7225313`，[B-APPLICATION-005](../evidence/stage-b/b-application-005-background-task-registration.md)）：schema v5 + `register_background_task`/`inspect_background_tasks`；29+7 测试。(7) [W16-005] ROAD-B-005 `InspectProcess` NL/CLI（commit `e40de48`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W16-005）+ clippy 修复 `e7f021e`/`68e214d`。各车道定向测试 + clippy/fmt 通过；CI/workspace 全仓门未在本增量后复跑；GitHub push 部分提交曾超时后重试。

> 本轮（2026-09-05 第七十五增量）波次 15 七车道全部 canonical 落地（W15-P 两次子 Agent 取消后编排者救回）。(7) [W15-P] runtime crash 联动 terminal 门（commit `a69e709`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) §4）：`resume_binding`/`resume_from_snapshot`/`snapshot_handler_entry` 经 `inspect_active_process_binding` fail-closed；`process_crash_propagation` 3 passed；仍为 PARTIAL_PASS（批量 cancel 传播/平台 kill 未做）。(1)–(6) 见第七十三增量（`2a607b5`/`5e5fae5`/`349fe9d`/`5c8f2de`/`446730f`/`9b262f3`）。定向测试 + clippy/fmt 通过；CI/workspace 全仓门未在本增量后复跑。

> 本轮（2026-09-05 第七十四增量）波次 15 收尾 integrator：七车道中六车道 canonical 落地、一车道未启动。(1)–(6) 见第七十三增量。(7) [W15-P] runtime crash 联动（runtime-tokio + process）——编排者取消后未 resume、写集未启动，不得冒充 DONE。§3 同步 B-IDENTITY/B-CAPABILITY/B-SEMANTIC/B-RUNTIME/B-ARTIFACT/ROAD-B-001/ROAD-B-006；五 crate 定向测试绿；push `9b262f3` 首次 GitHub 超时（~425s）后重试成功；CI/workspace/10K ignore 探针/runtime-tokio 全 crate 未在本增量复跑。

> 本轮（2026-09-05 第七十三增量）波次 15 七车道中六车道 canonical 落地、一车道（W15-P）子 Agent 首次取消后编排者重委派。(1) [W15-I] B-IDENTITY trusted-local key custody 最小前缀（commit `2a607b5`，[B-IDENTITY-003](../evidence/stage-b/b-identity-003-custody.md)）。(2) [W15-U] ROAD-B-001 rollback 最小前缀（commit `5e5fae5`，[B-APPLICATION-004](../evidence/stage-b/b-application-004-rollback.md)）。(3) [W15-N] B-CAPABILITY kill-window 故障矩阵（commit `349fe9d`，[B-CAPABILITY-004](../evidence/stage-b/b-capability-004-fault-matrix.md)）。(4) [W15-S] B-SEMANTIC admission 故障矩阵（commit `5c8f2de`，[B-SEMANTIC-009](../evidence/stage-b/b-semantic-009-fault-matrix.md)）。(5) [W15-A] B-ARTIFACT per-revision provenance（commit `446730f`，[B-ARTIFACT-006](../evidence/stage-b/b-artifact-006-provenance.md)）。(6) [W15-B] ROAD-B-006 阻塞 I/O 负向证明（commit `9b262f3`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.7）：`blocking_io_negative` 2 passed / 1 ignored；32→256 fiber 线程次线性 + 绝对上界；runtime-tokio 75 passed / 4 ignored（`--test-threads=1`）；10K ignore 探针未本地实跑。(7) [W15-P] runtime crash 联动（runtime-tokio + process）——首次子 Agent 取消（`cbf2740f`），重委派中，不得冒充 DONE。已落地六车道 push `9b262f3`→`origin/main`；CI/workspace 全仓门未在本增量后复跑。

> 本轮（2026-09-05 第七十二增量）波次 14 八车道全部 canonical 落地（W14-C 子 Agent 取消，编排者救回未提交候选后提交）。(1) [W14-M] ROAD-B-006 Activation meter 最小前缀（commit `c3b2a10`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.6）：`UsageAccumulator`/`WaitingIo` 边界累计 `external_wait`、Running 段累计 `active_cpu`；`activation_meter` 3 项 + runtime-tokio 73 passed；100K 探针/阻塞 I/O 负向/`backpressure_wait`/`suspended` 未做。(2) [W14-I] B-IDENTITY rotation kill-window 故障矩阵（commit `9777031`，[B-IDENTITY-002](../evidence/stage-b/b-identity-002-key-rotation.md) §5）：IOERR/ENOSPC/PowerLoss/torn WAL/replay storm 五窗；20 测试（+6）；HSM/custody/session 未做。(3) [W14-C] B-CONTROL NL 同义词白名单（commit `e66167e`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W13-C）：四命令 EN/ZH 变体 fail-closed 编译 + socket receipt 等价；55 测试；GUI 未接。(4) [W14-T] B-SEMANTIC Trust View 最小前缀（commit `0092707`，[B-SEMANTIC-008](../evidence/stage-b/b-semantic-008-trust-view.md)）：`inspect_trust_view` 只读派生 taint/verification/judgment/retraction；30 测试（+4）；Gate/vector checkpoint 未做。(5) [W14-R] B-RESOURCE-006 cost-receipt 故障矩阵（commit `0eac704`，[B-RESOURCE-006](../evidence/stage-b/b-resource-006-cost-receipt-aggregate.md) §4）：finalize 四窗零 src 改动；29 测试（+4）。(6) [W14-F] B-ARTIFACT Windows 目录 fsync（commit `27b205f`，[B-ARTIFACT-001](../evidence/stage-b/b-artifact-001-content-addressed-store.md) §Windows fsync）：`FILE_FLAG_BACKUP_SEMANTICS`+`FlushFileBuffers`；Windows 实机单测未跑。(7) [W14-K] ROAD-B-001 Slice K 接 uninstall（commit `fc5d7f1`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §9 / [B-APPLICATION-003](../evidence/stage-b/b-application-003-uninstall.md) §6）：demo 09c + 2 集成测试；9 passed；Task/Process teardown 未做。(8) [W14-2] 掉电层 2 首次实跑（commit `5c1ce6a`，[B-STORE-FS-SEMANTICS-001](../evidence/stage-b/b-store-fs-semantics-001-apfs-calibration.md) §8.5）：workflow_dispatch run [33895972272](https://github.com/cty12356541/llmos/actions/runs/33895972272) success（dm-flakey 44/44 baseline+power-cut）；M4/M6/M8 模型校准仍无专项数据。各车道定向测试 + clippy/fmt 通过；CI/workspace 全仓门未在本增量后复跑。

> 本轮（2026-09-05 第七十一增量）波次 13 六车道全部 canonical 落地。(1) [W12-P] B-PROCESS crash propagation 最小前缀（commit `833ee82`，[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md)）：schema v3 `mark_process_terminated`/`propagate_crash`、terminal 后 fiber incarnation 注册/resume/active readback fail-closed、重启幂等 replay；22 测试（+5）；仍为 PARTIAL_PASS（runtime 侧传播、平台 kill、Activation meter 未做）。同波次已落地：W12-J `0782403`、W12-U `2211521`、W12-K `0a7260f`、W12-C `0690d9b`、W12-S `c82ca7a`（见第七十/六十九增量）。本地 `nlos-process` 定向测试 + clippy/fmt 通过；CI/workspace 全仓门未在本增量后复跑。

> 本轮（2026-09-04 第七十增量）波次 13 编排者救回中止车道后五车道 canonical 落地、一车道未启动。(1) [W12-J] ROAD-B-006 structured join/detach（commit `0782403`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §5 追加）：`RuntimeAdapter::join_fiber`/`detach_fiber`、`FiberExit` 终态 Condvar、generation fence、implicit detach 槽位回收；spawn 后 Running 可见性竞态修复；`join_detach` 6 项 + runtime-tokio 全 crate 70 passed；Activation meter 未做。(2) [W12-U] ROAD-B-001 uninstall 前片（commit `2211521`，[B-APPLICATION-003](../evidence/stage-b/b-application-003-uninstall.md)）：schema v3 `uninstall_application` installed/disabled→uninstalled CAS + immutable receipt 幂等；31 测试；rollback/GC/运行中 Task 门未做。同波次已落地：W12-K `0a7260f`、W12-C `0690d9b`、W12-S `c82ca7a`（见第六十九增量）。W12-P process crash-propagation 子 Agent 取消/未启动——不得冒充 DONE。本地定向测试通过；CI 未在本增量后复跑。

> 本轮（2026-09-04 第六十九增量）波次 13 六车道启动、编排者中止后三车道 canonical 落地、三车道留未提交中止候选。(1) [W12-K] B-IDENTITY signing-key rotation 最小前缀（commit `0a7260f`，[B-IDENTITY-002](../evidence/stage-b/b-identity-002-key-rotation.md)）：`rotate_key` schema v2、双 fence CAS、immutable receipt、旧 generation 验签 fail-closed；11 测试（+1）；仍为 PARTIAL_PASS。(2) [W12-C] B-CONTROL ExportMetrics NL/CLI 前缀（commit `0690d9b`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W11-C 追加）：`export metrics`/`导出指标` 白名单 + CLI `export-metrics`，OpenMetrics 投影与 `export_metrics` parity；55 测试；仍为 PARTIAL_PASS。(3) [W12-S] B-SEMANTIC declassification receipt 最小前缀（commit `c82ca7a`，[B-SEMANTIC-007](../evidence/stage-b/b-semantic-007-declassification.md)）：schema v6、`issue_declassification_receipt`、Assertion admission taint 降标；26 测试（+4 declassification bin）；仍为 PARTIAL_PASS。W12-J join/detach（`join_detach` 6 项中 1 项失败）、W12-U uninstall（`application_authority.rs` 测试体未闭合、编译失败）、W12-P process crash prefix（写集未启动）——不得冒充 DONE。CI 未在本增量后复跑。

> 本轮（2026-09-04 第六十八增量）波次 11 六车道启动、用户中止后仅两车道 canonical 落地。(1) [W11-N] B-CAPABILITY Namespace hierarchy narrowing（commit `45c5341`，[B-CAPABILITY-003](../evidence/stage-b/b-capability-003-namespace-hierarchy.md)）：zero-padded 前缀子树 delegate/authorize/consume；Task exact match 不变；32 测试（+7）；仍为 PARTIAL_PASS。(2) [W11-U] ROAD-B-001 update 前片（commit `1cfb359`，[B-APPLICATION-002](../evidence/stage-b/b-application-002-update.md)）：`update_application` installed 状态内 CAS 推进代际 + manifest 变更门；27 测试（+7）；uninstall/rollback 未做。W11-J/W11-K/W11-C/W11-S 用户中止，工作区留未提交候选（runtime join/detach、identity rotation、NL export metrics、semantic declassification）——不得冒充 DONE。CI 未在本增量后复跑。

> 本轮（2026-09-01 第六十七增量）波次 10 四车道「最大并行」落地（W10-T/W10-R 超时被遗留 cargo 进程卡死拖累，产物经编排者救回；一次跨 crate API 连锁修复）。(1) [W10-T] B-TOPIC「扣费/信用」admission 执行（commit `30b6080`，b-topic-001 §追加）：payer 级信用账户（schema v8 immutable journal、身份域分隔派生、CHECK 武装余额）、publish 同事务扣减不足 typed 拒绝、republish 记子 payer、重放不双扣、verified readback 全量不变量（恒等式+身份重推导+spend→publication 证据解析）；attribution ledger 零改动；95 测试（+9）。(2) [W10-R] B-ARTIFACT「retention policy」（commit `a448fee`，[B-ARTIFACT-005](../evidence/stage-b/b-artifact-005-retention-policy.md)）：per-artifact retention_ms 显式设置 + 读取路径过期 fail-closed；与 GC 哲学定案（过期仅影响可读性不进删除集）；52 测试（+5）；其 resolve_head 加 now_ms 参数引发跨 crate 连锁，适配 nlos-task（sealed_at_ms 派生）与 commit-coordinator/slice-k（u64::MAX 保持原语义），三 crate 全绿（commit `6027f11`）。(3) [W10-K] B-CAPABILITY「call-limit 消耗账本」（commit `171d261`，[B-CAPABILITY-002](../evidence/stage-b/b-capability-002-call-limit-ledger.md)）：行使消耗 durable immutable 计数、幂等防双扣、耗尽 typed 拒绝；25 测试（+4）。(4) [W10-2] 掉电层 2 CI 车道（commit `f42d3fb`，b-store-fs-semantics-001 §层2 追加）：dm-flaky 虚拟化掉电 workflow（workflow_dispatch 手动触发，含 SIGKILL 时序降级分支）；workflow 交付未实跑如实登记。CI 三平台 success（`6027f11`）。

> 本轮（2026-09-01 第六十六增量）三车道落地（W9-V 经一次接管续建）。(1) [W9-C] ROAD-B-006 cancel/late-callback 矩阵（commit `6aab77c`，b-runtime-002 §追加）：durable wait 挂起中取消、唤醒/取消双序竞态终态唯一、取消后重 spawn 代次守卫、late-callback 不复活不 panic——§4 勾销 cancel/late-callback 项；structured join/detach API 未落地如实登记；64 测试（+6）。(2) [W9-V] B-SEMANTIC Judgment/Verification/Retraction admission（commit `b4fa406`，[B-SEMANTIC-006](../evidence/stage-b/b-semantic-006-judgment-verification-retraction.md)）：五类事件推进至四类落地（§17.2/§17.3/§17.4 最小子集），Retraction append-only 撤回行；22 测试（+3）；Trust View 集成等裁剪如实登记。(3) [W9-D] [议题 35](../discussions/35-TaskPlan声明面设计.md) 开档（commit `73dd232`）：TaskPlan/TaskNode 声明面四候选 + 推荐倾向 + **需用户决策清单**（manifest 扩 task 模板字段与 schema 冻结纪律交互等）——ROAD-B-004 剩余与 Task 模板桥的实现铺路。CI 慢核竞态复发一次并修复（`06718cc`：fiber replay settle 轮询加 async sleep 兜底，thread::sleep 死锁陷阱注释钉住）。CI 三平台 success（`06718cc`）。

> 本轮（2026-08-31 第六十五增量）「阶段 B 退出门冲刺」三轨道落地（本波次五车道因并行 cargo 构建锁互锁连环超时，产物经编排者串行收尾与双重实跑验证；根因与纪律已复盘）。(1) [W8-F] ROAD-B-006 前片（commit `e03ea91`，[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md)）：100K durable-wait fiber 承载 probe——2 tokio worker 恒定 4 线程承载 100K（spawn 202ms、RSS ~2KiB/fiber、唤醒子集精确、register_settle ~190s 为 fsync 瓶颈与 task probe 一致量级）；双独立实跑数据互相印证（register 190/211s、RSS 198/200MB）；cancel/late-callback 等其余门条款如实登记。(2) [W8-S] ROAD-B-004 前片（commit `0bb6095`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md)）：ScaleProfile 骨架 + TASK_PROFILE_10K 档 + 10K 实跑（注册 mean 1.77ms、10K 库上 permit p50 346µs 不退化、惰性查询面 key-scoped 断言）；TaskPlan/TaskNode 声明面未落地如实映射登记。(3) [W8-L] 生命周期补全（commit `f6b2a30`）：disable_application（schema v2 immutable 幂等回执、状态机 CAS、异键拒绝）+ Slice K demo 09b lifecycle 演示（重装推进代际→停用→fail-closed，实跑 EXIT=0）；修复 demo seed 冲突与 CI 新 lint（unused_async/fmt）。CI 三平台 success（`a54990e`）。

> 本轮（2026-08-30 第六十四增量）三车道并行落地下列成果。(1) [W7-M] B-TASK-006L 多入口 parity 收尾（commit `5490b75`，b-task-006l §追加）：全面勘察结论如实登记——生产 IPC 路径已全部收敛（三服务 lib+认证入口均走 handle_for_ipc，唯二裸 handle 在 conformance 冻结面与 nlos-ipc 设施 bin 不动）；补真正缺口：同一命令经 in-process/plain-socket/authenticated 三入口的 typed 失败（Rights/NotFound）与成功 Receipt 逐字节相等，52 测试——B-TASK-006L 遗留至此仅剩外部场景项。(2) [W7-A] B-ARTIFACT GC 执行最小前缀（commit `832c58a`，[B-ARTIFACT-004](../evidence/stage-b/b-artifact-004-gc-orphan-collection.md)）：collect_orphan_blobs 保守 GC——引用集三层防御（全 revision+全 staged 含已发布+head），只删可证明孤儿；delete-then-receipt 排序保证 committed 回执永真；schema v5 immutable 幂等回执；cache 保留域分离；kill-window 精简矩阵双向；47 测试——单写者纪律前提与无自动触发/retention 如实登记。(3) [W7-Z] ADR-0014 冻结标记机械化（commit `7b2e357`，[B-SCHEMA-015](../evidence/stage-b/b-schema-015-registry-freeze-marker.md)）：REGISTRY frozen 字段（前 6 项 true/PrincipalHandshake false）+ registry_frozen() 查询；wire 零扰动实证（check-generated 零 diff）；21 测试。证据补提交 `b563d17`。CI 三平台 success（`7b2e357`）。

> 本轮（2026-08-30 第六十三增量）三车道并行落地下列成果。(1) [W6-R] ROAD-B-003 剩余可做项补全（commit `b4de16e`，[B-TASK-ROAD-B003-GAPS](../evidence/stage-b/b-task-road-b003-gaps.md)）：跨 Task handle 泄漏（T1 permit/attempt 身份在 T2 全部 task-scoped 路径 typed 拒绝零部分状态，双向）与 snapshot 漂移（root-only 与 head 前进两种漂移均 Conflicted 终态 fence 不可复活）——ROAD-B-003 六项中可做四项（双 Attempt 唯一提交/cancel 竞态/handle 泄漏/snapshot 漂移）全部落地，provider cache 降级与投机副作用 fence 因 provider 面未落地登记不适用；接管车道（前代理超时中断于验证门与证据环节，补完 clippy 修复与证据落档）；nlos-task 全量 253 passed 零失败。(2) [W6-P] Slice K Process 物化接线（commit `e66411b`，b-slice-k-001 追加）：fiber spawn 前经 ProcessAuthority 注册 durable process binding（generation/fence），fiber 字段改取注册结果；crash recovery 断言绑定行存活代次不变重放幂等；demo 增 materialize-process 步骤——缺口清单再勾销一项。(3) [W6-G] C# 探针补全 4/4（commit `a6ad75b`，b-sdk-csharp-001 追加）：Envelope 家族全四条 golden byte-equal + roundtrip，16/16 PASS 与 Go 探针对齐。CI 三平台 success（`a6ad75b`）。

> 本轮（2026-08-30 第六十二增量）三车道并行落地下列成果。(1) [W5-D] 双 Attempt 竞争与 cancel/commit 竞态场景（commit `3500c9c`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §竞争追加）：两种请求顺序均恰好一个 CommitPermit Issued、败者 typed Superseded 终态且重试 fail-closed（InvalidAttemptState），胜者唯一提交 head=1 且二次 converge 幂等空；cancel/commit 双向竞态按 TaskAuthority 实测语义断言（permit-first 线性化：cancel 不清 permit 收敛仍完成唯一提交；cancel 先发：双 Attempt 闭 + CancelledBeforeEffect 回执重放）——议题 31 §6 条 2-3「理念空白的构造性证明」在纵切面首次落地，ROAD-B-003 前片证据。(2) [W5-N] 受限语法自然语言控制前缀（commit `9eb868d`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md)）：双语白名单解析器编译为既有 ControlCommand（编译器前端非特权路径），ack 句法显式携带 CAS 期望（NL-AMBIG-001），NL 句与直接构造经真 Unix socket dispatch 的 Receipt 逐字节相等——ROAD-B-005 等价路径首片构造性证据；9 新测试。(3) [W5-A] [ADR-0015](./adrs/0015-dual-layer-untrusted-execution-isolation.md)（commit `76d04c8`）：exp8 candidate 晋升 canonical，双层隔离（独立 host Process + 进程内 Wasmtime 按信任档分层）七条决定逐条对齐实测，GuaranteeTier 挂接按 §10.4 + [TCB-DOWNGRADE-001]，B-SANDBOX 结论定案。CI 三平台 success（`76d04c8`）。

> 本轮（2026-08-30 第六十一增量）Slice K 纵切面首次端到端贯通。新 crate `nlos-slice-k`（commit `43b7d37`）：SliceKRuntime 统一组装七权威（identity/artifact/application/task/clock/operation/runtime），[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) 落档管理 README 第一纵切面全链——signed Package → verify → install Application → Task/Attempt → CommitPermit → Fiber 执行 Driver Operation（register/dispatch/complete）+ stage + plan → converge → TaskCommitReceipt → cancel 路径（CancelledBeforeEffect + runtime scope 取消）→ crash recovery（drop 全部权威 → reopen → converge_pending 收敛至 head=1，二次 converge 幂等空）→ inspect；demo bin（slice-k-demo）全链可 grep 输出，3 集成测试全绿；只用已落地公开 API 组装零新语义，缺口如实登记（TaskSpec 无自由字段致 application↔task 关联在 slice 层、NL 路径未接、多 Attempt 竞争未含）。同波次：B-TASK-006M 未决项首片 OpenMetrics 文本 renderer（commit `16c0fc0`，42 测试，sink 消费者 + fail-closed label 验证）；C# golden 探针（commit `380931d`，dotnet 8.0.424 官方 SHA512 校验 + 手写 codec 零依赖，两条 golden byte-equal + roundtrip 14/14 PASS）。CI 三平台 success。议题 31 的 Slice K 证据门自此有实体——后续沿缺口清单推进（Task 模板桥、多 Attempt 竞争、NL 控制）。

> 本轮（2026-08-30 第六十增量）CI 修复链 + 两波次并行实现。CI 链（7 commit，`da16081`→`baf86fa` 三平台复绿，外部遗留 Windows 编译错 + CI stable 新 lint chunks_exact + cfg 盲区群 + SQLite URI 平台坑 + create_dir_all code 123 + fiber_replay CI 慢核竞态断言，确立 nightly 双工具链 clippy 与 file:/// URI 归一等纪律并注入后续车道指令）。波次 2（3 车道，commit `9177f1c`/`4c1387f`/`2c424da`）：[B-APPLICATION-001](../evidence/stage-b/b-application-001-installation-authority.md) 新 crate nlos-application（verified package → durable installation，七项绑定守卫 + 状态机 trigger + clock 镜像故障矩阵，20 测试）；nlos-clock schema v2 wall 域（v1→v2 additive 迁移、双域论证分离、WallSource 注入源、回拨/重启不回退）+ nlos-identity at_clock 验签变体（取代上层传时间占位，34 测试）；nlos-ipc handshake::transport 认证传输设施（authenticated_serve_one/connect + endpoint binding 派生 + nonce 单次性，32 测试）。波次 3（3 车道，commit `d005f15`/`8d3da50`/`885ef23`）：三服务认证接线全部落地——SystemControl（envelope caller 与 verified principal 绑定 + CLI --auth，31 测试）、WaitControl（principal 域分隔幂等键派生 + inspect_wall 零副作用读，18 测试）、TakeoverControl（两层签名关系文档化 + authenticated-ipc feature，14 测试）——ADR-0011 的「10+ 工作包跨 Principal 尾部」至此全部接线。补 Windows CI 句柄时序修复（`bdbed11`：application 测试清理 best-effort）。验证：各车道定向门 + 双工具链 clippy/fmt 全绿，CI 三平台 success；B-TASK-006L 遗留仅全量生产 caller 迁移与 NL 路径。详见各 evidence 追加（b-task-006l/b-wait-001 §9/b-task-008c2g-ipc §5.5/b-control/b-clock/b-identity/b-application-001）。

> 本轮（2026-08-29 第五十九增量）按用户「最宽宽度并行」指令以 8 车道波次落地七项决策的首批实现（写集两两不相交，逐车道原子提交；FIBER/CTRL/PKG 三车道因队列/无活动超时由接管代理勘察后续建）：CLOCK 新 crate `nlos-clock`（AuthorityClock 单调水位 CAS + 幂等 tick 回执 + 7 项故障矩阵，11 测试，commit `57e6197`）；FS 掉电层 1 APFS 语义校准矩阵（fault VFS 写边界丢失 ≡ 同长度真实 WAL 截断恢复，11 测试，commit `1a40c37`；全仓跑暴露 oracle 对 xWrite 粒度过规格的间歇性失败，改为从实测字节推导，commit `1239a35`，8 连跑验证）；AUTH ADR-0011 握手最小前缀（`nlos.sabi.PrincipalHandshake` 入 REGISTRY 第 7 项 additive + golden + 三语言生成物同步 + nonce 一次性注册表 + 真实 Unix socket roundtrip，41 测试，commit `b0badd5`）；PKG Package manifest 签名验证（Ed25519 经 identity 当前 key generation、内容寻址绑定同事务防 TOCTOU、schema v4 immutable receipt + 故障注入，43 测试，commit `90e0420`）；CTRL B-CONTROL 控制面最小前缀（ControlCommand 统一 dispatch 走 SystemControl 既有 handler + CLI 真实 Unix socket、两路径 Receipt 逐字节等价钉住，23 测试，commit `ba9ff9e`，含 harness accept 空闲超时竞态修复与 HEAD 快照隔离复跑）；SANDBOX exp8 Wasmtime/WASI vs host process 四维实测（fuel/epoch 精度、内存 enforcement、capability 面收敛、故障隔离；结论为 candidate 建议后续 ADR，commit `3df1603`）；GOLANG Go golden 探针（路线 B 手写 wire codec——protoc/buf 缺失；四条 golden 逐字节一致 + roundtrip + 边界值 + unknown 字段保留；Go 1.27.0 临时工具链镜像 SHA256 校验，commit `b8fd98c`）；FIBER ADR-0012 全量（channel v3/task v41 binding+fiber 代次列幂等迁移、消费侧登记入口镜像 register_wait、投影扩展 effect/queue、入口快照 latest-only+终态 GC+SnapshotUnavailable 接线、incarnation CAS+supersede sweep，四 crate 350 测试，修复前代理 state_seq BLOB/INTEGER CAS 类型 bug，commit `1497220`）。验证矩阵：全仓 test fail-fast 前半 395 passed + 下游缺口定向补跑 178 passed（commit-coordinator/takeover-control/topic/wait/wait-control）+ 各车道门，零失败；clippy `--workspace --all-targets --all-features -D warnings` 与 fmt --all 全绿。详见 [B-CLOCK-001](../evidence/stage-b/b-clock-001-authority-clock.md)、[B-STORE-FS-SEMANTICS-001](../evidence/stage-b/b-store-fs-semantics-001-apfs-calibration.md)、[B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md) §握手追加、[B-ARTIFACT-003](../evidence/stage-b/b-artifact-003-package-signature.md)、[B-CONTROL-001](../evidence/stage-b/b-control-001-control-command-cli.md)、[B-SANDBOX-001](../evidence/stage-b/b-sandbox-001-isolation-comparison.md)、[B-SDK-GO-001](../evidence/stage-b/b-sdk-go-001-golden-probe.md)、[B-PROCESS-002](../evidence/stage-b/b-process-002-fiber-replay.md) §ADR-0012 追加。

> 本轮（2026-08-29 第五十八增量）决策批次落档：用户在决策会话中定案七项悬置决策，以四个 ADR 与排程变更持久化。(1) Slice K 纵切面立即全量并行（控制面/沙箱/打包车道与地基收尾同跑，B-CONTROL/B-SANDBOX 车道开放）；(2) 跨进程 Principal 认证采用签名贯穿（challenge-response 握手 + ADR-0010 签名命令 wire 化）并将 AuthorityClock 纳入设计范围，解锁 10+ 工作包跨 Principal 尾部（[ADR-0011](./adrs/0011-ipc-principal-auth-signature-passthrough.md)）；(3) B-PROCESS-002 三未决定案：effect/queue 登记式投影、handler 入口快照 latest-only、fiber 代次借 B-PROCESS-001 generation 权威（[ADR-0012](./adrs/0012-fiber-projection-registration-and-entry-snapshot.md)）；(4) verify-then-commit + 有界收敛升格为跨 authority 提交正式契约，coordinator 家族长期未决关闭（[ADR-0013](./adrs/0013-cross-authority-verify-then-commit-contract.md)）；(5) 真实掉电验证采用分层阶梯（层 1 文件系统语义矩阵优先开道，层 2 虚拟化掉电进 CI，层 3 硬件抽验 channel/wait/task 三权威）；(6) schema 注册表通道冻结：现有 6 canonical 条目即时冻结 v1-beta additive-only，认证/时钟面作 v2 additive 落表（[ADR-0014](./adrs/0014-schema-channel-freeze-v1-beta.md)）；(7) B-SDK-LANG-EVAL 解封末位排队（Go/C# golden 探针随波次携带）。全部为决策/排程落档，无实现发生，各工作包实现状态不变。

> 本轮（2026-08-29 第五十六/五十七增量）落地用户定案的两条线。schema 线：`nlos.sabi.WaitControl` canonical 化入 nlos-schema REGISTRY 第 6 项（canonical proto 源 + 10 对 bounded codec，wire 字节不变，wait-control 局部校验单层化、13 项测试零修改，gen/ 生成物补齐 `schema:check-generated` 恢复通过，commit `020c0bb`）+ conformance server bin 与 TS/Python 客户端（三 scene、失败 envelope 形状、跨进程重启 durability，`npx tsx`/`python3` 端到端 exit 0，commit `afa26c2`）。fiber 线（B-PROCESS-002 开张）：ADR-0009 最小前缀——BindingEventProjection 按 binding 投影 wait 事件流、ResumableBinding 契约（框架在任何 arming 前 fail-closed 校验计划）、resume_binding 复用 arm_durable_row（satisfied/pending/already_woken/cancelled 分桶、二次 resume 幂等重放）、SnapshotResumable 占位，commit `c5144a8`；runtime-tokio 55 passed / 1 ignored、nlos-wait 26、nlos-wait-control 13 全部无回归。commits：`020c0bb`/`afa26c2`/`c5144a8`。effect/queue 投影、B 快照实现、conformance CI job 接入未决。详见 [B-PROCESS-002](../evidence/stage-b/b-process-002-fiber-replay.md) 与 [B-WAIT-001](../evidence/stage-b/b-wait-001-durable-wait-registry.md) §8。

> 本轮（2026-08-29 第五十五增量）将「跨进程等待」从 blocked-by 降级为**分级解阻塞**：新 crate `nlos-wait-control` 按 SystemControl 先例提供本地信任域传输前缀——WaitAuthority 五操作经 SABI envelope IPC 暴露（handle/handle_for_ipc、authorizer 注入、mutation 幂等键绑定、durable receipt 证据、失败映射 envelope），13 项测试含真实 Unix socket roundtrip；**跨 Principal 认证继承上游未决**（B-TASK-006L 真实 Capability/Principal 仍开放）。同轮以讨论议题 34 开档 fiber 执行状态重建设计（事件溯源续跑倾向/受控快照兜底，ADR 定案前不实现，commit `99d75f6`）。commit `f5fed22`；nlos-wait-control 13 passed / 0 failed，workspace clippy/fmt 全绿。详见 [B-WAIT-001](../evidence/stage-b/b-wait-001-durable-wait-registry.md) §7 与 [讨论 34](../discussions/34-fiber执行状态重建设计.md)。

> 本轮（2026-08-29 第五十三/五十四增量）按依赖顺序关闭 `B-TOPIC-001` 与 `B-WAIT-001` 的剩余可推进项（语义均经 ADR 补记代行，含被否候选与复审触发器）。波次 A 双车道并行：匹配谓词最小前缀（精确名/尾通配 `prefix*`，subscribe_pattern 枚举 + create_topic attach，attached_by 溯源，投递零改动，schema 对象存在性追踪迁移，commit `852098a`，74 passed）∥ wait 侧 rehydration（rearm_channel_waits 把 PENDING durable waits 重挂新 fiber，satisfied/pending 双桶携 future，placeholder 早到消费，durable 零副作用，commit `d3cb9a5`，runtime-tokio 45+1）。波次 B 串行（同 crate）：payer 计量 ledger（immutable ledger 行 identity 自校验 + UNIQUE 防双记，advance 首次跨过记账/compact 无覆盖前缀记 Unallocated，三向对账恒等式 attributed+unallocated+unsettled==total 修正任务书两向式结构漏洞，旁路 trim 协议违例钉住，commit `fc64a20`，86 passed）。**跨进程等待登记 blocked-by B-TASK-006L**（真实 Capability/Principal 认证权威未决），不实现。workspace clippy/fmt 全绿。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §10–§11、[B-WAIT-001](../evidence/stage-b/b-wait-001-durable-wait-registry.md) §6。

> 本轮（2026-08-29 第五十二增量）关闭 `B-TOPIC-001` 已知限制「retention 保守上界」：schema v5 为 publication 行补 payload 长度元数据（不复制消息体），retention 字节检查恢复 ADR-0007 补记精确公式——订阅者落后 channel consume 点的遮蔽窗口不再退化为全量保守值，消除对发布者的误拒；legacy 哨兵行混合模式取 max(精确和, retained) 永不低估，backlog_precision 如实上报。commit `fa62a00`；nlos-topic 63 passed / 0 failed（新增 4 项），workspace clippy/fmt 全绿。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §9。

> 本轮（2026-08-29 第五十一增量）落地 `B-WAIT-001` 已登记后续「runtime-tokio 消费接线」，commit + wakeup 契约在单机内闭环：`TokioRuntimeAdapter::wait_for_channel`（durable 注册 + 内存等待同入口，gate 顺序镜像 wait_for_operation；durable WOKEN/CANCELLED 立即解析；PENDING 且高水位已满足自 notify 翻转后立即 Woken，显式 notify 无轮询；同 key 取代者 Cancelled）与 `TokioChannelWakeSink::deliver`（commit 侧 notify 后非阻塞投递，早到缓冲/重复幂等）；run_fiber 终态 purge 与 shutdown 覆盖新注册表；runtime 取消不清 durable 行（显式 cancel_wait 专属）。nlos-wait 增 `channel_high_water` helper。commit `3b005e6`；nlos-runtime-tokio 37 passed / 1 ignored（新增 9 项）、nlos-wait 26 / nlos-channel 27 无回归，workspace clippy/fmt 全绿。fiber rehydration（等待方崩溃后重建等待）与跨进程等待仍为后续。详见 [B-WAIT-001](../evidence/stage-b/b-wait-001-durable-wait-registry.md) §5。

> 本轮（2026-08-29 第五十增量）开张 `B-WAIT-001`（B-PROCESS 家族 durable wait registry 前缀，commit+wakeup 锚点）：按用户 2026-08-29 架构选择（[ADR-0008](./adrs/0008-durable-wait-registry-authority.md)：独立 crate 归属 + enqueue/commit 后显式幂等 notify、无轮询）两波次落地。波次 1 双车道：新 crate `nlos-wait`（schema v1：register_wait 经 channel owner 回读绑定 fence 快照、WaitId 域分隔派生、notify_commits 单事务批量 CAS `PENDING→WOKEN` + 回执重放不重复翻转、cancel 按 WaitId、binding_digest trigger 冻结 + 读时重derive、重启 replay）与 ADR-0008（被否候选：扩展 process/outbox；TokioWakeSink 接线与 fiber rehydration 登记后续）；波次 2：13 项 kill-window 故障矩阵——notify 跨权威窗口双向证明（翻转与回执同生同灭无部分翻转）、三入口 IOERR/ENOSPC、PowerLoss 双向、torn WAL、replay storm、cancel CAS 窗口、注入后 trigger 守卫仍有效，零缺陷钉住。三个 canonical commit：`401c817` / `04839cc` / `7acded5`；nlos-wait 26 passed / 0 failed，nlos-channel 27 无回归，workspace clippy/fmt 全绿。仍为单机 H3 / PARTIAL_PASS：runtime 接线、fiber rehydration、跨进程等待、真实掉电未决。详见 [B-WAIT-001](../evidence/stage-b/b-wait-001-durable-wait-registry.md)。

> 本轮（2026-08-29 第四十八增量）关闭 `B-TOPIC-001` 未决项「retention 执行」（语义经 [ADR-0007 补记](./adrs/0007-topic-service-single-log-fanout.md)，延续代行决策）：retained_bytes/retention_ms 以发布侧 pre-write 背压执行——未消费 backlog + 新 payload 超字节上界、或最老被滞后持有 entry 超时间上界 → `TopicRetentionExhausted` typed 拒绝零部分状态；QUARANTINED 滞差不计入（与 delivery attempts 正交）；零删除语义不变（compact 仍为唯一删除路径）；schema 零变更。commit `504a311`；nlos-topic 59 passed / 0 failed（新增 9 项），workspace clippy/fmt 全绿。仍为单机 H3 / PARTIAL_PASS：无后台驱逐/跨 topic 聚合、真实 payer 计量、匹配谓词、wakeup、跨进程/多机、真实掉电未决。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §8。

> 本轮（2026-08-29 第四十七增量）关闭 `B-TOPIC-001` 未决项「delivery attempts 执行」（语义经 [ADR-0007 补记](./adrs/0007-topic-service-single-log-fanout.md)，用户未即时应答按推荐语义执行）：publish 成功 enqueue 的同一事务内对滞后 ACTIVE 订阅者按条计费（首条无积压免费、追平不清零），达到策略 delivery_attempts 翻转 `QUARANTINED`——poll 对其 `DeliveryQuarantined` fail-closed，advance/unsubscribe 权利保留，peer 与发布者不受影响，零消息删除；`reinstate_with_token` 显式恢复（token 校验、清零计数、cursor 保持、幂等重放）。schema v4 幂等迁移；3 项既有测试按计费语义最小修正（意图保留）；新增 topic_delivery_attempts 9 项。commit `c74e5f4`；nlos-topic 50 passed / 0 failed，workspace clippy/fmt 全绿。仍为单机 H3 / PARTIAL_PASS：计数无运行时投递循环、恢复非自动、无后台驱逐/跨 topic 聚合、已 trim 哨兵行长度不可恢复、真实 payer 计量、匹配谓词、wakeup、跨进程/多机、真实掉电未决。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §7。

> 本轮（2026-08-28 第四十六增量）关闭 `B-TOPIC-001` 已登记后续项「token-free 旧入口弃用」：`advance`/`unsubscribe` 加 `#[deprecated]`（note 指引 `*_with_token`），生产代码零内部调用（薄封装委托非弃用 inner），既有测试机械 allow 零逻辑改动，新增 2 项双向行为等价抽测（弃用入口 ↔ token 入口 receipt 逐字节相等）。commit `a356f97`；nlos-topic 41 passed / 0 failed，workspace clippy/fmt 全绿。注意：增量 45/46 的提交（`3d42dc6`/`178f25e`/`a356f97` + 本文档提交）push 时遇 github.com 网络不可达，先落地本地待恢复后统一推送，本地领先 origin/main。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §6。

> 本轮（2026-08-28 第四十五增量）关闭 `B-TOPIC-001` 未决项「ack 消费身份绑定」：advance/unsubscribe 原只凭调用者报名 subscriber_key 即可冒充推进游标（SubscriptionId 为公开派生值）——subscribe 现签发 authority 派生 consumption token（subscription_id + subscription_generation 域分隔派生，镜像 channel fencing token），新增 advance_with_token / unsubscribe_with_token additive 入口，token 不匹配零写入 fail-closed；重订代次 +1 换发、旧 token fail-closed；schema v3 幂等迁移既有行重推导；token-free 旧入口保留（channel 先例），弃用为已登记后续。commit `3d42dc6`；nlos-topic 39 passed / 0 failed（新增 7 项），workspace clippy/fmt 全绿。仍为单机 H3 / PARTIAL_PASS：token 为对称证明非跨进程认证，delivery attempts、自动 republish、真实 payer 计量、匹配谓词、retention 执行、wakeup、跨进程/多机、真实掉电未决。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md) §5。

> 本轮（2026-08-28 第四十四增量）开张 `B-TOPIC-001`：按用户 2026-08-28 架构选择（[ADR-0007](./adrs/0007-topic-service-single-log-fanout.md)：Topic 服务层单 log + per-subscriber cursor，否决 per-recipient 拷贝）落地 Topic fanout 最小前缀。波次 1 两车道并行：新 crate `nlos-topic`（schema v2，自有 SQLite authority，Channel 保持唯一队列事实源、Topic 不复制消息体）——create_topic 经 Channel owner 回读绑定 fence 快照、RSM-FANOUT-001 全参数策略 fail-closed、subscribe max_recipients admission、publish 恰好一次 enqueue + PENDING_ENQUEUE 崩溃窗口补投收敛（verify-then-commit）、poll/advance per-subscriber 单调 CAS 慢消费者隔离、compact 钳制 min-live-cursor；波次 2 两车道并行：republish cascade 预算（父行 guarded UPDATE CAS 递减耗尽 fail-closed、深度上界 pre-write、父链环检测 CorruptRecord、预算 = 初始 depth − durable 子行数审计不变量、同 key replay 不双扣不双投）与 14 项 kill-window 故障矩阵（PENDING_ENQUEUE 跨权威 PowerLoss 双向收敛、topic/channel 双侧 torn WAL、advance CAS 窗口、compact 钳制；无缺陷钉住，悬空 ENQUEUED 态文档化且检测路径已断言）。四个 canonical commit：`adb552c`（ADR）/ `89f966e`（crate 核心）/ `345a959`（cascade）/ `05ff1ff`（故障矩阵）；nlos-topic 32 passed / 0 failed，workspace clippy/fmt 全绿。仍为单机 H3 / PARTIAL_PASS：delivery attempts、自动 republish、真实 payer 计量、匹配谓词、retention 执行、wakeup、跨进程/多机、真实掉电未决。详见 [B-TOPIC-001](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md)。

> 本轮（2026-08-28 第四十三增量）推进 `B-CHANNEL-001` 的 queue delivery 与 fault matrix（两车道并行 worktree，合并验收后分四个原子提交）：车道 Q 落地 owner 侧 durable 队列最小前缀——schema v2（`channel_queue_entries` STRICT immutable + trigger 守卫 DELETE 仅 compaction、`channel_queue_cursors` consume/trim 双 high-water、`channel_queue_bytes` backlog/retained 簿记，v1→v2 幂等预检迁移），`enqueue`（pre-write 校验 → idempotency → fencing CAS → capacity admission `QueueFull` 零部分状态 → sequence 分配，单 Immediate 事务）、`receive`（零写有序窗口，per-channel 跨 generation 全序）、`ack`（单调 CAS，回退/越界 fail-closed）、`compact`（钳制 min(trim_to, consume)，未消费永不删除）、CorruptRecord 交叉校验与重启 replay（commit `7faae15`，11 项新测试）；车道 F 以 13 项 kill-window 故障矩阵验证既有 create/rotate/proof 边界——pre-commit IOERR/ENOSPC 零幻影行、commit 点 PowerLoss 双向收敛、torn WAL tail 33 点穷举（五表同生同灭双向证明）、rotate CAS 无中间代、replay storm 幂等（commit `c6c9ffd`，fault VFS 经 SQLite URI 路由）。矩阵抓出反例 D-1：`inspect_channel` head fence 交叉校验为空转自比（JOIN 装配后与同列自身复核），篡改 head fence 不被拦截——车道 G 改为以最新 immutable generation 行（fence+generation）为权威对照并转正回归测试（commit `0c9b3f1`），复查无其他同款空转。nlos-channel 27 passed / 0 failed / 0 ignored、workspace clippy/fmt 全绿。Topic routing/fanout、payer accounting、commit+wakeup（依赖 B-PROCESS wait registry）、ack 消费身份绑定、跨进程/多机、真实掉电仍未决。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md) §9。

> 本轮（2026-08-26 第四十二增量）以三车道并行波次关闭 `B-CHANNEL-001` 全部三个已登记后续项（struct 化收尾）：车道 C 新增 `EffectPermitAuthorities<'a>`（operation+channel 双 Option 槽）与 `request_effect_permit_with_authorities_struct`——双 gate 同事务依次回读比对、都通过才 mint，seal→mint 之间任一 authority rotate fail-closed，失败零持久化，replay 只信 Task 行；车道 B 新增 `FinalizeSpec<'a>`（semantic_authority/semantic_plan/persisted_envelope/authority_lease/resource_authority 五 Option 槽）与 `finalize_commit_v3_with_spec` additive 入口，钉住并修复两个梯子不可表达缺口（persisted envelope+resource authority 组合、semantic guard+resource receipts 无 plan）；车道 A 对 store.rs 15 个梯子变体（seal 8 + permit 7）加 `#[deprecated]` 并逐一核验槽位映射等价，豁免 lease 入口（struct 无 lease 槽），25 个测试文件纯机械 allow。三个 canonical commit：`e8a7256` / `ff6ccab` / `88a9770`（写集不相交，单一 integrator 按 lib.rs hunk 拆分原子提交）。workspace 全仓门 `cargo test --workspace` 558 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。梯子函数只弃用未移除（future breaking change）。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md) §8。

> 本轮（2026-08-24 第四十一增量）关闭 `B-CHANNEL-001` 未决项「combined 全-authority 构造器」并消除既有功能缺口：新增导出 `Authorities<'a>` 边界结构体（artifact/process/semantic/resource/operation/channel 六个 Option 字段，Clone/Copy/Default，presence-flag Debug）与 `seal_task_write_set_with_authorities_struct` / `request_commit_permit_with_authorities_struct` 两个 additive 入口——边界解构进既有 inner，内层签名零改动，既有梯子构造器全部保留不变。此前混合 kind-6+kind-7（Operation+Channel）写集经任一梯子变体均不可 seal（已实证钉住为回归测试：双侧精确 conflict reason），现可经 struct 入口 seal → permit freeze 双重复验 → replay 字节相等；rotation 在 freeze 期 fail-closed、authority 缺席给出精确 conflict reason。`nlos-task` 229 passed / 0 failed / 0 ignored（223 基线 + 6 项新 combined_authority_seal 测试，既有测试文件零修改），workspace 全仓门 `cargo test --workspace` 543 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。梯子构造器移除/弃用、finalize 家族吸收、effect-permit 组合为已登记后续。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md) §7。

> 本轮（2026-08-24 第四十增量）关闭 `B-CHANNEL-001` 未决项「EffectPermit channel gate」：新增 `request_effect_permit_with_channel_authority`（镜像 `73a8b49` activation gate 模式）——ChannelTopicBinding 槽在铸造 one-shot EffectPermit 前经 `inspect_endpoint_proof` 回读**当前 generation** proof，并对 sealed 三元组（participant_id/participant_generation/admission_receipt_id）逐字节比对；seal 与 mint 之间 rotate 使当前 proof 代际前进，mint 自然 fail-closed（`TaskWriteSetConflict`），owner 错误以 `ChannelParticipantAuthority` 包裹；replay 优先且只信 Task 行（重启 + 全新空 authority fixture 反证）；失败调用零持久化；legacy 与 operation 变体路径不变（既有基线背书）；validation-only，无 schema/model/migrations/lib.rs 变更。`nlos-task` 223 passed / 0 failed / 0 ignored（217 基线 + 6 项新 effect_channel_gate 测试），workspace 全仓门 `cargo test --workspace` 537 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md) §6。

> 本轮（2026-08-24 第三十九增量）把 `B-CHANNEL-001` 的 Channel endpoint proof 接入 Task 侧（关闭未决项「TaskWriteSet/participant registry 接线」）：新增 `register_channel_participant`（`inspect_endpoint_proof` owner 回读 → ChannelTopic code 4 注册，generation 不符 typed mismatch）；TaskWriteSet effect endpoint 新 kind `ChannelTopicBinding`(code 7)——seal 时经 owner proof 解析三元组（authority 缺席 fail-closed），permit freeze 前逐字节复验 participant_id/generation/admission_receipt_id，seal 与 permit 之间 rotate 自然破坏等价比较（stale fence）；schema v40 v24 式表重建扩 CHECK `1..7`（幂等预检，`migrate_v24` 宽测试单调修正为接受 1and6||1and7，未知形状仍 fail-closed）；root 域保持 `/v1` 不变，旧 seal 逐字节 replay 一致；新公开面仅 `seal_task_write_set_with_channel_authority` / `request_commit_permit_with_channel_authority`（legacy authority-free 路径不变）。`nlos-task` 217 passed / 0 failed / 0 ignored（211 基线 + 6 项新 channel_endpoint 测试），workspace 全仓门 `cargo test --workspace` 531 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。EffectPermit channel gate 与 combined 全-authority 构造器为已登记后续缺口。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md) §5。

> 本轮（2026-08-24 第三十八增量）把 `B-OP-FENCE-003` 的 activation proof 接入 Task 侧 EffectPermit 签发（未决项第一项「TaskWriteSet 消费接线」）：新增 `request_effect_permit_with_operation_authority`（镜像 v24 commit-permit 梯子，authority 在 replay 检查后、mint 前线程化注入）——OperationBinding 端点的 effect slot 在铸造 one-shot EffectPermit 前必须通过 `inspect_activation_proof` 且 `proof.operation == handle`（存在性 + 精确 generation，validation-only：不新增 schema、不持久化 activation 事实）；replay 优先且不重读 owner（重启 + 全新空 authority fixture 验证，Task 行是 replay 权威）；registered-only/prepared-only/stale-generation 均 typed fail-closed 且零部分状态（失败调用零持久化）；legacy authority-free 路径行为不变（强制边界仅在新变体，先例一致），非 Operation endpoint 直通。`nlos-task` 211 passed / 0 failed / 0 ignored（204 基线 + 7 项新 effect_activation_gate 测试），workspace 全仓门 `cargo test --workspace` 525 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。仍是单机验证，不声称跨 authority activation。详见 [B-OP-FENCE-003](../evidence/stage-b/b-op-fence-003-dispatch-activation-readback.md) §4。

> 本轮（2026-08-24 第三十七增量）补上 `B-TASK-008C2G-RES-COMMIT` 的桥接 kill-window 故障注入矩阵（`resource_bridge_fault_injection.rs`，11 项测试，验证矩阵而非功能、零生产代码改动、未发现缺陷）：resource-only 与 mixed 两条 rung × 六类窗口——pre-commit `IOERR`/`ENOSPC` typed fail-closed、commit 点 `PowerLossAfter`（invisible→同请求重做 byte-equal `Committed` / kill-9 visible→`Replayed` 逐字节幂等）、torn WAL tail（截断后整体隐藏、重做聚合完整）、replay storm（含 lease 变体，3+1 次重放零重复）、mixed 双侧同生同灭（receipt/嵌套行/plan 翻转一起出现或消失，"只有一侧"中间态双向证明不可能）。所有场景从 durable prefix 收敛，无幻影行/无半套嵌套集合/无双重提交；故障注入全部指向 Task authority 连接（fault VFS），owner 保持 immutable。`nlos-task` 204 passed / 0 failed / 0 ignored（193 基线 + 11），workspace 全仓门 `cargo test --workspace` 518 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy/fmt 全绿。仍是 verify-then-commit + 幂等收敛，不声称跨 authority 原子性或真实掉电（kill-9 页面缓存存活、`PowerLossAfter` 为模型化丢写）。详见 [B-TASK-008C2G-RES-COMMIT](../evidence/stage-b/b-task-008c2g-resource-cost-commit.md) §6。

> 本轮（2026-08-24 第三十六增量）补上 `B-TASK-008C2G-RES-COMMIT` 的 Semantic+Resource 混合 finalize rung：新公共 API `finalize_commit_v3_with_semantic_publications_and_resource_authority[_and_authority_lease]` 在双 authority 预校验（Semantic owner 逐 append 证明重读 + plan READY 门；每个封存 Reservation 经 `inspect_cost_receipt` FINALIZED 门 + 七项绑定比对）之后，于同一 Task 终态事务写入 semantic publications 与 resource cost receipts 双嵌套收据集合；replay（permit Closed）只信任 Task 行——重启后以全新空 SemanticAuthority + 空 ResourceAuthority 重放证明对两个 owner 均零读取；`7431372` 引入的 `semantic && resource` 混合 fail-closed 守卫移除，纯单权威变体行为不变。`nlos-task` 193 passed / 0 failed / 0 ignored（23 个 test 二进制 = 186 基线 + 7 项新 mixed 测试），workspace 全仓门 `cargo test --workspace` 507 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy `--workspace --all-targets --all-features -D warnings` 与 fmt 全绿。仍是 verify-then-commit，**不声称跨 authority 原子性**；kill-window 故障矩阵/真实掉电与 CI 仍未决。详见 [B-TASK-008C2G-RES-COMMIT](../evidence/stage-b/b-task-008c2g-resource-cost-commit.md) §5。

> 本轮（2026-08-24 第三十五增量）推进 `B-TASK-008C2G-RES-COMMIT`：Task 侧 Resource cost-receipt 消费接线落地——resource-aware v3 finalize 从 permit 绑定的 sealed `TaskWriteSet.resource_reservations` 推导精确 Reservation 集合，在 Task 事务打开之前逐项调用 `ResourceAuthority::inspect_cost_receipt`（B-RESOURCE-006 owner 全量聚合，FINALIZED 门 + 闭合 high-water），并在同一 Task 终结事务内写入 schema v39 两张 STRICT immutable 子表（父表 per Reservation 全量明细、子表 per consumption sequence）；重放（permit Closed）只信任 Task nested 行、不重读 Resource owner（空 owner authority 重放测试证明）。[ADR-0005](./adrs/0005-task-write-set-authority-first.md) 补记 authority-first 决策：调用方不提供任何成本事实，public/internal API 均不接受 activation/finalization ID、consumption sequence、usage 或 refund 数值。`nlos-task` 186 passed / 0 failed / 0 ignored（22 个 test 二进制，含 6 项新 resource_commit 测试）；首次解锁的 workspace 全仓门 `cargo test --workspace` 500 passed / 0 failed / 2 ignored（两项既有 100K scale probe）、clippy `--workspace --all-targets --all-features -D warnings` 与 fmt 全绿。仍为 `PARTIAL_PASS`：跨 authority 原子性（verify-then-commit 边界）、Semantic+Resource 混合 finalize rung（当前 fail-closed）、kill-window 故障矩阵/真实掉电与 CI 均未决，不外推。详见 [B-TASK-008C2G-RES-COMMIT](../evidence/stage-b/b-task-008c2g-resource-cost-commit.md)。

> 本轮（2026-08-24 第三十四增量）推进 `B-RESOURCE-006`：本提交为 Resource owner 侧补上 cost-receipt 聚合回读——新增 `ResourceCostReceipt` / `ResourceAuthority::inspect_cost_receipt`（FINALIZED 门 + activation/finalization 七项绑定等式 + 按 `sequence` 有序 consumptions 恰好闭合 owner high-water，任一不一致一律 `CorruptRecord` fail-closed）；聚合不接受任何 caller 提供的成本事实，重启后逐字节 replay，无 schema 变更、无新写路径。`nlos-resource` 25 passed / 0 failed，clippy/fmt 干净。owner-side only，不声称 Task 桥接：TaskAuthority 消费接线、endpoint 签名 effect proof、聚合故障矩阵与真实掉电仍未决。详见 [B-RESOURCE-006](../evidence/stage-b/b-resource-006-cost-receipt-aggregate.md)。

> 本轮（2026-08-24 第三十三增量）推进 `B-OP-FENCE-003`：本提交为 durable `prepare_dispatch → activate_dispatch` 边界补上 owner 侧 activation 回读——新增 `OperationActivationProof` / `SqliteOperationStore::inspect_activation_proof` 与 `StoreError::OperationNotActivated`（exact `OperationId + Generation` 回读，generation fence、preparation 一致性、activation receipt 身份重推导与 owner 状态机交叉复核；prepared 未激活 fail-closed）；重启 replay 与 cancel 后 durability 由测试覆盖，`nlos-store` 11 个 test target 48 passed / 0 failed / 1 ignored（既有 100K scale probe），clippy/fmt 干净。仍为 `PARTIAL_PASS`，不改变跨 authority 未决状态。详见 [B-OP-FENCE-003](../evidence/stage-b/b-op-fence-003-dispatch-activation-readback.md)。

> 本轮（2026-08-24 第三十二增量）补齐 `B-CHANNEL-001` 的文档债：canonical commit `6b7285e`（`feat: add durable channel endpoint authority`，已推送 `origin/main`）在本提交完成 Evidence 与进度单同步——单机 durable Channel endpoint authority 最小前缀（owner 派生 ChannelId、generation/fencing token CAS rotate、authority 派生 `TaskParticipantId` endpoint proof、WAL+FULL 重启 replay 与 idempotency/stale generation fail-closed），本地 3 项测试与 clippy/fmt 已通过；该提交触发的 Rust cross-platform/MSRV run [32649416604](https://github.com/cty12356541/llmos/actions/runs/32649416604)、Pages run [32649416595](https://github.com/cty12356541/llmos/actions/runs/32649416595) 与 Schema fuzz smoke [32649416610](https://github.com/cty12356541/llmos/actions/runs/32649416610) 均成功。范围仅限 endpoint authority（identity/generation fence/participant proof），保持 `PARTIAL_PASS`；queue delivery、Topic routing/fanout、payer accounting、TaskWriteSet/participant registry 接线、fault matrix 与跨进程语义仍未决。详见 [B-CHANNEL-001](../evidence/stage-b/b-channel-001-endpoint-authority.md)。

> 本轮（2026-08-23 第三十一增量）将其他任务已推送的三条独立切片纳入 canonical 进度：`f6530fc` 持久化 Operation `prepare → activate` owner boundary，`9e57694` 增加 Resource activation→consume→finalize 重启前缀，`a9f5afe` 增加多 Artifact 记录故障前缀与重启收敛；本地 workspace、相关 targeted test、Clippy/fmt 均通过。最新代码基线为 `a9f5afe`，Rust cross-platform/MSRV run [32629828391](https://github.com/cty12356541/llmos/actions/runs/32629828391) 与 Pages run [32629828373](https://github.com/cty12356541/llmos/actions/runs/32629828373) 均成功。三项仍是 `PARTIAL_PASS`，不改变完整 TaskWriteSet、跨 authority atomicity、真实掉电或 Capability/Principal/trusted-clock 决策门。

> 本轮（2026-08-23 第三十增量）补强 `B-TASK-008C2G-COORD` 的 Artifact publication pending restart scan：新增双 Artifact owner publication receipt 前缀，丢弃并重开两 authority 后仅由公开 `converge_pending` 消费两个原始 receipt、写入单条 TaskCommitReceipt 并收敛两 Artifact head 与 plan 为 `FINALIZED`；本轮代码基线为 `3d274ab`，Rust cross-platform/MSRV CI [32627556597](https://github.com/cty12356541/llmos/actions/runs/32627556597) 与 Pages [32627556621](https://github.com/cty12356541/llmos/actions/runs/32627556621) 均成功。该证据仍是单机 bounded recovery，详见 [B-TASK-006E](../evidence/stage-b/b-task-006e-cross-authority-coordinator.md) §6.1。

> 本轮（2026-08-23 第二十九增量）补强 `B-TASK-008C2G-COORD` 的 mixed Effect + Semantic fault-prefix/restart matrix：新增 owner publication、Task consumer receipt consumption、READY 后 terminal finalize 三个 mixed 故障边界；目标测试二进制共 7 项（4 项 baseline + 3 项新增），均从 durable prefix 经公开 `converge_pending` 收敛。本轮代码基线为 `3d274ab`，Rust cross-platform/MSRV CI [32627556597](https://github.com/cty12356541/llmos/actions/runs/32627556597) 与 Pages [32627556621](https://github.com/cty12356541/llmos/actions/runs/32627556621) 均成功。该证据仍只覆盖本地 SQLite/VFS 故障模型，不外推真实掉电、跨机器原子提交、外部 provider attestation 或完整 TaskWriteSet，详见 [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.4。

> 本轮（2026-08-23 第二十八增量）补强 `B-TASK-008C2G-COORD` 的 mixed Effect + Semantic restart convergence：新增 5 项集成测试，持久化 mixed finalize envelope，完成 Semantic owner publication 与 optional Effect close，重开 TaskAuthority 后仅由公开 `converge_pending` 收敛为单条 TaskCommitReceipt/`FINALIZED`；该证据仍是单机 bounded recovery。本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。详见 [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.3。

> 本轮（2026-08-23 第二十七增量）补强 `B-SCHEMA-014` 的跨语言 recovery contract：为 `ArtifactRecoveryOperationsSnapshot` 增加固定 deterministic protobuf golden，Python/TypeScript bytes 逐字节一致并覆盖 optional retry/ack、enum、failure authority/id 与 alerts 截断；本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。详见 [B-SCHEMA-014](../evidence/stage-b/b-schema-014-system-control-recovery-contract.md)。

> 本轮（2026-08-23 第二十六增量）补强 `B-TASK-006M`：`FlappingHealth` 验证单次 metrics export 使用同一 health snapshot，lifecycle/counter/gauge sink failure matrix 验证首错短路；metrics 专属测试现为 3 项（本轮新增 2 项），本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。详见 [B-TASK-006M](../evidence/stage-b/b-task-006m-recovery-metrics-export.md)。

> 本轮（2026-08-23 第二十五增量）补强 `B-TASK-008C2G-IPC`：新增 `TakeoverControl::handle_for_ipc`，普通 duplex 与 Unix 拒绝 caller 统一 typed failure envelope；crash-hook conformance server 保留 outcome-bearing `Result` 分支，未声称全仓零手工包装。本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.4。

> 本轮（2026-08-23 第二十四增量）补强 `B-TASK-008C2G-COORD` 的 Semantic pending restart scan：新增集成测试，先持久化 owner publication 前缀并模拟 TaskAuthority 重启，再由公开 `converge_pending` 仅凭 durable plan/expectation 完成 owner replay、Task receipt 消费和终态 finalize。5 项测试、targeted Clippy/fmt 已通过；Rust cross-platform/MSRV run [32614979438](https://github.com/cty12356541/llmos/actions/runs/32614979438)、Pages [32614979403](https://github.com/cty12356541/llmos/actions/runs/32614979403) 与 Schema fuzz smoke [32614979395](https://github.com/cty12356541/llmos/actions/runs/32614979395) 均成功；仍是单机双 authority bounded evidence，不外推完整 TaskWriteSet 或跨 authority 原子提交。详见 [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md)。

> 本轮（2026-08-23 第二十三增量）补强 `B-TASK-006M`：新增 backend-neutral metrics catalog 顺序/名称契约测试，并验证 sink 首次失败后立即短路；使用真实临时 `SqliteTaskAuthority`，不引入平台 exporter 或诊断文本。2 项新增测试、`nlos-system-control` crate、fmt/Clippy 已通过；Rust cross-platform/MSRV run [32614979438](https://github.com/cty12356541/llmos/actions/runs/32614979438)、Pages [32614979403](https://github.com/cty12356541/llmos/actions/runs/32614979403) 与 Schema fuzz smoke [32614979395](https://github.com/cty12356541/llmos/actions/runs/32614979395) 均成功。详见 [B-TASK-006M](../evidence/stage-b/b-task-006m-recovery-metrics-export.md)。

> 本轮（2026-08-23 第二十二增量）继续收敛 `B-TASK-006L`/`B-SCHEMA-009`：新增 `SystemControl::handle_for_ipc`，让 IPC caller 统一把 handler 错误转换为 typed `SabiFailure`；真实 Unix IPC 新增拒绝请求回传 `RIGHTS + DO_NOT_RETRY`、空 payload/Operation/Receipt 的验证。修正 Rust/TypeScript/Python common SABI validator：已知终止失败可无 Operation/Receipt，成功响应仍必须有 effect evidence，`UNCERTAIN`/`EFFECT_UNKNOWN`/`PARTIAL` 的重试与 Receipt 约束不放宽。Rust workspace、三语言 schema conformance、Clippy/fmt 已通过；真实 Capability/Principal/trusted-clock 仍不在本轮猜测范围。详见 [B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md) 与 [B-SCHEMA-009](../evidence/stage-b/b-schema-009-common-sabi-semantics.md)。

> 本轮（2026-08-23 第二十一增量）推进 `B-TASK-006L` 的横向控制面缺口：`SystemControlError` 新增有界 `SabiFailure` 分类与脱敏 `failure_envelope`，覆盖契约、期限、权限、冲突、状态、durability、driver、not-found、fenced 和 unsupported；新增映射/重试安全/相关性保留测试。另新增真实 Windows named-pipe `RecoverySystemControl` 成功提交 + durable Receipt replay 测试；本地 `nlos-system-control` 11 项、workspace、Clippy/fmt 已通过，三平台 + MSRV Rust CI [32588868965](https://github.com/cty12356541/llmos/actions/runs/32588868965) 与 Pages [32588868943](https://github.com/cty12356541/llmos/actions/runs/32588868943) 均成功。该增量仍不声称 transport-neutral handler 已自动接入每个 IPC server，也不等同真实 Capability authority、Principal peer attestation 或 trusted-clock anti-replay。详见 [B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md)。

> 本轮（2026-08-23 第十九增量）推进 `B-TASK-008C2G-IPC-EXTERNAL-TIMING-KILL`：新增不依赖 server crash hook 的 TypeScript/Python 外部 supervisor 入口；客户端用 OS CSPRNG 采样 0–64ms 延迟，在请求发出后直接以 SIGTERM/SIGKILL（Windows 为 TerminateProcess 等价路径）终止服务，再用同一 authority/identity 与同一 idempotency key 重启，macOS 本地各 8 trials 均恢复为单行 signed/`LocallyCovered` record 且 replay 逐字节一致；三平台手动 workflow [32584668341](https://github.com/cty12356541/llmos/actions/runs/32584668341)、常规 Rust + MSRV CI [32584611547](https://github.com/cty12356541/llmos/actions/runs/32584611547) 与 Pages [32584611605](https://github.com/cty12356541/llmos/actions/runs/32584611605) 均成功。该证据不定位 commit phase，也不等同真实断电。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.3。

> 本轮（2026-08-23 第二十增量）推进 `B-TASK-008C2G-COORD-SEM-FAULT-1`：Semantic publication coordinator 新增 named SQLite VFS 测试入口和 9 项本地故障前缀/重启矩阵，覆盖 owner `IOERR`/`ENOSPC`、`PowerLossAfter`、WAL 撕裂尾部、Task consumer 写失败及 READY 后终态 finalize 写失败；所有场景均保持 durable prefix、单 publication receipt 和单次 TaskCommitReceipt；常规 Rust + MSRV CI [32584611547](https://github.com/cty12356541/llmos/actions/runs/32584611547) 与 Pages [32584611605](https://github.com/cty12356541/llmos/actions/runs/32584611605) 均成功。该证据不外推真实硬件掉电、跨机器原子提交或 Principal attestation。详见 [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.1。

> 本轮（2026-08-22 第十七增量）推进 `B-TASK-008C2G-IPC-RANDOM-CRASH-MATRIX`：测试专用 server 以固定 seed 派生 40–160ms 的确定性延迟，在提交前/后各覆盖 3 个延迟点；TypeScript/Python 每格在 `RANDOM_CRASH_READY` 后于首三分之一延迟处以 SIGTERM/SIGKILL 终止服务，再以同一 authority/identity 与同一 request/idempotency key 重启，均恢复为单行 durable signed `LocallyCovered` record，第二次 replay 逐字节一致。macOS 本地 Rust feature、TS/Python conformance、schema typecheck、Clippy/fmt 已通过；三平台 + MSRV run [32562950737](https://github.com/cty12356541/llmos/actions/runs/32562950737)（Windows/Ubuntu/macOS/MSRV 全部成功），Pages run [32562950732](https://github.com/cty12356541/llmos/actions/runs/32562950732) 成功（head `6aca122`）。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.1。

> 本轮（2026-08-22 第十八增量）推进 `B-TASK-008C2G-IPC-LONG-SOAK`：新增独立 TypeScript/Python 分钟级入口，默认各运行 60 秒目标压力、8 轮、32 个真实 Unix/named-pipe 连接；每轮保持连接后并发提交同一 idempotency key，跨 fresh fixture session 累积至少 64 秒压力，所有 response 的 context、原始 protobuf payload 和最终单行 `LocallyCovered` durable record 均一致。TS 默认运行 `elapsed_ms=76750`，Python 默认运行 `elapsed_ms=76965`，两者均 `calls=2048`；短回归也通过。新增手动三平台 workflow run [32570025502](https://github.com/cty12356541/llmos/actions/runs/32570025502) 已在 Ubuntu/Windows/macOS 全部执行 TS/Python long soak 并成功；常规三平台 + MSRV run [32564230619](https://github.com/cty12356541/llmos/actions/runs/32564230619) 与 Pages run [32564230617](https://github.com/cty12356541/llmos/actions/runs/32564230617) 亦成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.2。

> 本轮（2026-08-21 第十六增量）推进 `B-TASK-008C2G-IPC-SIGNAL-CRASH-MATRIX`：测试专用 server 新增 `NLOS_TAKEOVER_CONTROL_HOLD_BEFORE_COMMIT` 提交前保持钩子（发出 `PRE_COMMIT_READY`），与既有 `NLOS_TAKEOVER_CONTROL_HOLD_AFTER_COMMIT`（`COMMIT_READY`）组成提交前/后 × SIGTERM/SIGKILL 四格信号级崩溃矩阵；TypeScript/Python 对每格在 marker 后杀死服务进程，再以同一 authority/identity 与同一 request/idempotency key 重启，均恢复为单行 durable signed record，第二次 replay 逐字节一致。本地 Rust workspace 448 项、schema lint/check-generated/typecheck、两语言 conformance、Clippy/fmt 已通过；三平台 + MSRV run [32448381893](https://github.com/cty12356541/llmos/actions/runs/32448381893)（Windows/Ubuntu/macOS/MSRV 全部成功），Pages run [32448381900](https://github.com/cty12356541/llmos/actions/runs/32448381900) 成功（head `3a4a73db`）。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.99。

> 本轮（2026-08-21 第十五增量）推进 `B-TASK-008C2G-IPC-HIGH-CONNECTION-SOAK`：测试专用 server 支持 1–8 轮批次；TypeScript/Python 各启动 32 个真实 Unix/named-pipe 连接，保持连接后并发提交同一 idempotency key 的不同 caller/context，连续 4 轮共 128 个会话，所有 durable record 逐字节一致且最终单行 `LocallyCovered`。本地 Rust feature/workspace、schema typecheck、两语言 conformance、Clippy/fmt 已通过；三平台 + MSRV run [32400691280](https://github.com/cty12356541/llmos/actions/runs/32400691280)（Windows/Ubuntu/macOS/MSRV 全部成功），Pages run [32400691270](https://github.com/cty12356541/llmos/actions/runs/32400691270) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.98。

> 本轮（2026-08-20 第十四增量）推进 `B-TASK-008C2G-IPC-WAL-TAIL`：测试专用 `takeover-control-conformance` server 在真实 handler commit 后截断最后一个 SQLite WAL commit frame 的中段并发出 `WAL_TORN_READY`；TypeScript/Python 客户端 kill 进程、清理 `-shm` 索引后用同一 authority/identity 重启，确认恢复丢弃撕裂尾部，原 request/idempotency key 重做收敛为单行、逐字节 replay 的 `LocallyCovered` signed record。本地 TakeoverControl 10 项、workspace/格式/静态检查与两语言 conformance 已通过；三平台 + MSRV run [32374724436](https://github.com/cty12356541/llmos/actions/runs/32374724436)（Windows/Ubuntu/macOS/MSRV 全部成功），Pages run [32374724524](https://github.com/cty12356541/llmos/actions/runs/32374724524) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.97。

> 本轮（2026-08-19 第十三增量）推进 `B-TASK-008C2G-IPC-MULTI-CONNECTION`：feature-gated server 将真实 Unix socket/Windows named pipe 的并发连接数配置限制为 2–32，TypeScript/Python 各以 8 个独立 request/correlation/caller identity、共享同一 idempotency key 同时连接；所有 response context 各自匹配，durable signed record 逐字节一致，server 最终只保留一行并达到 `LocallyCovered`。本地 TakeoverControl 10 项、workspace 448 项、schema lint/generation/typecheck、两语言 IPC conformance、feature clippy/fmt 已通过；三平台 + MSRV run [32235500125](https://github.com/cty12356541/llmos/actions/runs/32235500125)（head `45f7f5c`）全绿，Pages run [32235500056](https://github.com/cty12356541/llmos/actions/runs/32235500056) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.96。

> 本轮（2026-08-19 第十二增量）推进 `B-TASK-008C2G-IPC-CRASH-RESTART`：feature-gated conformance server 在实际 `TakeoverControl::handle` 成功提交后发出 `COMMIT_READY` 并暂停，TypeScript/Python 客户端 kill 服务进程，再以同一 authority/identity 数据和同一 request/idempotency key 重启；两种客户端均验证恢复为单行 durable signed record，后续 replay 逐字节一致。本地 TakeoverControl 10 项、workspace 448 项、schema lint/generation/typecheck、两语言 IPC conformance、feature clippy/fmt 已通过；三平台 + MSRV run [32229735359](https://github.com/cty12356541/llmos/actions/runs/32229735359)（head `a99a5d5`）全绿，Pages run [32229735358](https://github.com/cty12356541/llmos/actions/runs/32229735358) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.95。

> 本轮（2026-08-19 第十一增量）推进 `B-TASK-008C2G-IPC-POWERLOSS`：在实际 `TakeoverControl` IPC handler 上通过 fault VFS 注入 `PowerLossAfter { remaining: 0 }` 静默丢写；handler 返回的 signed record 在关闭并重开 authority 后不可见，coverage 回到 `Partial`，同一 request/idempotency key 重做后恢复为单行 signed、`LocallyCovered` durable record。本地 TakeoverControl 10 项、workspace 448 项、feature clippy/fmt 已通过；三平台 + MSRV run [32197845869](https://github.com/cty12356541/llmos/actions/runs/32197845869) 与 Pages run [32197845859](https://github.com/cty12356541/llmos/actions/runs/32197845859) 均成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.94。

> 本轮（2026-08-19 第十增量）推进 `B-TASK-008C2G-IPC-FAULT-MAPPING`：在实际 `TakeoverControl` IPC handler 上通过 fault VFS 注入 SQLite `IOERR` 与 `ENOSPC` 写失败；两种故障均映射为 typed `DURABILITY + RETRY_SAME_IDEMPOTENCY_KEY`，失败时不产生 durable row，解除注入后以同一 idempotency key 重试恢复为已验签、`LocallyCovered` 的单行记录。本地 TakeoverControl 9 项、workspace 447 项、feature clippy/fmt 已通过；三平台 + MSRV run [32196354141](https://github.com/cty12356541/llmos/actions/runs/32196354141) 已通过，Schema fuzz smoke run [32196354132](https://github.com/cty12356541/llmos/actions/runs/32196354132) 与 Pages run [32196354259](https://github.com/cty12356541/llmos/actions/runs/32196354259) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.93。

> 本轮（2026-08-19 第八增量）推进 `B-TASK-008C2G-IPC-CONFORMANCE`：新增 feature-gated `takeover-control-conformance` server，TypeScript/Python 客户端按 manifest 构造生成的 `SubmitBarrierObservationRequest`，通过同一 `TakeoverControl` handler 在两条 IPC 连接上完成 signed observation、verified signer/Receipt 回读和 durable replay；Unix socket 本地通过，Windows named-pipe 路径已接入同一 CI 命令；三平台 + MSRV [run 32192662820](https://github.com/cty12356541/llmos/actions/runs/32192662820) 已通过，Pages [run 32192662841](https://github.com/cty12356541/llmos/actions/runs/32192662841) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md)。

> 本轮（2026-08-19 第九增量）推进 `B-TASK-008C2G-IPC-CONCURRENCY`：两个独立 IPC caller 在多线程 Tokio harness 中同时提交同一 signed observation（request/caller identity 不同），handler 与单写 SQLite authority 将其线性化为一条 durable row；两边都返回相同 verified record，coverage 保持 `LocallyCovered`。本地 7 项 TakeoverControl Rust 测试通过；三平台 + MSRV [run 32194086430](https://github.com/cty12356541/llmos/actions/runs/32194086430) 已通过，Pages [run 32194086576](https://github.com/cty12356541/llmos/actions/runs/32194086576) 成功。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.92。

> 本轮（2026-08-19 第七增量）推进 `B-TASK-008C2G-CROSS-TERM-ADOPTION`：schema v38 新增独立 immutable `task_cross_term_adoption_receipts`，`adopt_permit_across_takeover` 将旧 `QUARANTINED` permit 绑定到 completed takeover、exact fence root、reopened successor registry/assignment 和 live successor lease；核心 effect reconcile、close、v3 finalize 改用 successor registry binding，禁止新 EffectPermit/dispatch，且同 key/restart 逐位回放。新增 `cross_term_adoption.rs` 真实 takeover→registry reopen→adoption→reconcile→finalize 链；`nlos-task` 180 项、workspace 444 项通过（另 2 项既有 scale probe ignored），clippy/fmt 已通过；Rust cross-platform verification 与 MSRV 通过 [run 32187907894](https://github.com/cty12356541/llmos/actions/runs/32187907894)，Pages 部署通过 [run 32187907830](https://github.com/cty12356541/llmos/actions/runs/32187907830)。详见 [B-TASK-008C2G-CROSS-TERM-ADOPTION](../evidence/stage-b/b-task-008c2g-cross-term-adoption.md)。截至该历史检查点，TS/Python conformance 与 Windows named pipe round-trip 尚未完成；第八增量已接入并由三平台 + MSRV run [32192662820](https://github.com/cty12356541/llmos/actions/runs/32192662820) 通过。其余限制为远端 cleanup/endpoint attestation、Artifact/Semantic high-level 跨 term 路径。

> 本轮（2026-08-18 第四增量）主线推进：`B-TASK-008C2G-COMPLETION` takeover 完成与 successor assignment 激活——解锁 v32–v35 刻意推迟的最终语义：coverage `LocallyCovered` 且 manifest 全部成员观察经 principal 验签（v36 signer 列非空）时，`complete_authority_takeover` 单事务原子完成 receipt `Pending→Complete` + `new_assignment_id` 写入 + 旧 assignment `Fenced` CAS + 新 term successor assignment（Active）激活；unsigned 观察类型化拒绝（新 `BarrierObservationUnsigned`），**验签工作兑现为协议强制**。schema v37 以 v24 式整表拷贝放宽 v32 两处表级 CHECK 并把无差别 immutable trigger 窄化为唯一合法终态转移（其余 UPDATE 仍 ABORT，authority_lease.rs 既有裸 UPDATE 断言零修改通过）；FK 父表拷贝经迁移窗口 `foreign_keys` 事务外切换 + `foreign_key_check`/FK-ON 插入回滚双重验证。新 `takeover_completion.rs` 9 测试（signed 完成链/byte-equal replay/unsigned 拒绝/ManifestUnavailable/expired 与 wrong lease 拒绝/完成后 immutability/v36→v37 迁移含 FK 完整性/fault-VFS IoErr 行）。`nlos-task` 176 全过（167+9）、三套 takeover 系 fault 矩阵回归全绿、workspace 440 全过；三平台 CI + MSRV 已通过（[run 32115886849](https://github.com/cty12356541/llmos/actions/runs/32115886849)）。registry 保持冻结、cross-term adoption 为 NEXT。详见 [B-TASK-008C2G-COMPLETION](../evidence/stage-b/b-task-008c2g-takeover-completion.md)。

> 本轮（2026-08-18 第五增量）推进 `B-TASK-008C2G-SUCCESSOR-REGISTRY`：新增 `reopen_successor_registry` 本地 hand-off——已完成 takeover receipt + 精确 successor lease 下，把 `FrozenForTakeover` participant registry 以 `prior_root` 链入 successor generation `Open`，completion 时的 successor assignment CAS `Active→Fenced`，新 registry-bound assignment `Active` 原子插入并推进 Task `control_epoch`；既有 lease-bound permit path 随后可在新 generation 签发，permit 冻结后 registry 进入 `FrozenForPermit`。重开 replay 不新增行，completion replay 允许原 successor assignment 已被合法 rotation fence 的 durable 形态。`takeover_completion.rs` 新增 3 项（12 项全过），`nlos-task` 179 项全过，workspace 443 项通过（2 项既有 scale probe 保持 ignored）；详见 [B-TASK-008C2G-SUCCESSOR-REGISTRY](../evidence/stage-b/b-task-008c2g-successor-registry.md)。限制：participant tuple 尚未跨 authority 重新 attestation，旧 permit cross-term adoption、TS/Python conformance 与 Windows named pipe round-trip 仍为下一门。

> 本轮（2026-08-18 第三增量）主线推进：`B-TASK-008C2G-IPC` 签名 barrier 观察的跨进程提交——新 `nlos.sabi.TakeoverControl` v1.0（registry 第 5 schema + TS/Python 生成物 check-in）与新 crate `nlos-takeover-control`（零状态 handler 持 `&SqliteTaskAuthority + &IdentityAuthority` + pluggable authorizer，单一 MUTATION 方法 `submit_barrier_observation`，SABI idempotency key 强制）；信任模型显式解耦 caller 与签名 issuer（capability 授权 caller、identity authority 验证远端 participant 签名，响应 signer 字段取 verified proof）；偿还 006L 之债：`to_sabi_failure` 完整 typed 错误→SabiFailure 映射表（RIGHTS/CONFLICT/STATE/NOT_FOUND/INVALID_ARGUMENT/DURABILITY/DRIVER/NOT_SUPPORTED + retry 指引），失败以合法响应信封跨 IPC；测试 6 项含真实 Unix socket + ServiceDirectory negotiate + **ExactPeerAuthorizer 真实 peer 门控**与 IPC 级幂等 replay。workspace 431 测试全过（415+16），clippy/fmt/schema lint/typecheck/gen-drift 全绿；三平台 CI + MSRV 已通过（[run 32111164855](https://github.com/cty12356541/llmos/actions/runs/32111164855)，含 Windows 两项平台缺陷修复；fuzz smoke run 32109263752 同批通过）。详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md)；限制：Rust-only conformance（SystemControl 先例）、无时间窗防重放、ExactPeerAuthorizer 是 OS 凭证非 principal attestation。

> 本轮（2026-08-18 第二增量）主线推进：`B-TASK-008C2G-BARRIER-SIG` 补齐签名写路径 F1–F6 故障注入矩阵（`barrier_signature_fault_injection.rs` 7 测试：kill-9 中断无幻影签名行、commit 后崩溃逐位保留、IoErr/ENOSPC typed fail-closed 无半截状态、PowerLossAfter/撕裂尾部幻影不可见且重做 receipt id 经独立派生锚定一致、解除后继续至 `LocallyCovered`；全程公开 signed API，identity DB 保持健康，每场景独立 integrity_check）；并实证 term-3 takeover 不可构造性——冻结 registry 上 term-3 fence 被 `AuthorityLeaseBindingMismatch` 结构性 fail-closed，跨 takeover 签名重放无目标。`nlos-task` 167 测试全过（159+8）、clippy/fmt 清洁、零 `src/` 改动；三平台 CI + MSRV 已通过（[run 32104369935](https://github.com/cty12356541/llmos/actions/runs/32104369935)，head `54df911`）。

> 本轮（2026-08-18）主线推进：`B-TASK-008C2G` 声明的下一门第一项落地——takeover barrier observation 接入 NLOS principal 签名验证（[B-TASK-008C2G-BARRIER-SIG](../evidence/stage-b/b-task-008c2g-barrier-principal-signature.md)）：`nlos-identity` 新增 `KeyPurpose::BarrierObservationSigning` 与 `verify_barrier_observation_signature`（八步链对齐 semantic 先例、零新增错误变体）；`nlos-task` schema v36 为 observation 表增加五个可空 signer 列（coupled 触发器强制同现同缺，旧行 NULL 不伪造），新公开 API `record_authority_takeover_barrier_receipt_signed` 在共享观察校验（manifest membership + root 复算）后对含服务端 `fence_set_root` 的 domain-separated preimage 验签，signer 列写入取 verified proof 而非 caller 自报；coverage 判定、parent completion、successor 激活语义不变。workspace 415 测试全过（404 基线 + 11 新增），clippy/fmt 清洁；三平台 CI + MSRV 1.97 job 已通过（[run 32099012698](https://github.com/cty12356541/llmos/actions/runs/32099012698)，MSRV job 首次实跑）。另本轮早前完成全项目评估后的四项工程风险消除（pump 类型化错误、store-fault clippy 恢复、CI 缓存/scale-probe/MSRV/dependabot、TaskStore 迁移链拆分），见下方注记与提交 `ca29756`/`9098c53`/`80f2cef`/`458bd57`。

> 本轮（2026-08-18）工程风险消除：全项目深度评估后落地四项加固——`nlos-runtime-tokio` outbox pump 线程启动 `.expect` 改为类型化 `OutboxPumpStartError`（提交 `ca29756`）；`nlos-store-fault` 显式恢复 clippy all/pedantic 约束、消除 lint 盲区（`9098c53`）；CI 接入 rust-cache、新增夜间 scale-probe job（`--include-ignored` 首次将两个 10 万级规模探针纳入 CI）与 MSRV 1.97 校验 job、dependabot（`80f2cef`）；`nlos-task` 7373 行 store.rs 的 35 个迁移函数机械拆分至 `migrations.rs`、零行为变化（`458bd57`）。workspace 404 测试全过、fmt/clippy `-D warnings` 全绿；三平台 CI + MSRV job 已通过（run 32099012698）。

> 近期增量（`B-RESOURCE-005` + `B-TASK-008C2G-FAULT` 故障矩阵系列，2026-08-16~17，明细见第 3 节表格与对应 Evidence）：`finalize_fault_injection.rs`（7 测试）验证 kill-9/commit 后崩溃/IoErr/ENOSPC/PowerLossAfter 下 finalize 双重记账无幻影 receipt/overlay/退款且重做 receipt id 确定性一致；`lease_binding_fault_injection.rs`（7 测试）覆盖 v28/v29 lease-bound permit 签发/finalize/adoption 三写事务同型 F1–F4 矩阵；schema v27–v35 lease/takeover 表组 F1–F4 矩阵（7 测试）；schema v35 barrier observation endpoint-supplied digest 持久化（v33/v34 历史行保留 `NULL`）、barrier 写入与 coverage 路径 canonical `exact_fence_set_root` fail-closed 复算、fence member manifest inspect root/presence 一致性校验。takeover/lease-binding 两轮矩阵已通过三平台 CI（run 31962738904 / 31963113968）；resource 侧矩阵已随 run 32099012698 通过三平台复验。

> 本轮新增：`B-RESOURCE-004` 已补上缺少 effect-closed final usage 证明时的 Resource QUARANTINED freeze、immutable QuarantineReceipt 与迟到 consume 拒绝；该分支不移动余额、不冒充最终结算。
>
> 本轮继续新增：`B-SEMANTIC-004` 已补上 Semantic outbox owner-bound 单调 ACK writer；ACK 只表示 transport observation，不提升为 checkpoint/publication proof。`B-SEMANTIC-005` 再由 SemanticAuthority 生成 owner-derived publication receipt 与 local log-prefix checkpoint（schema v4）。`B-OP-FENCE-002` 又补上 durable Operation registration row 的 owner-derived endpoint proof/readback；旧 generation 在 proof 生成前拒绝。`B-TASK-008C2G-OP` 再将该 proof 接入 TaskWriteSet per-effect endpoint、participant registry 与 permit 前复核；schema v24 只扩约束并保留历史行。

> 状态：`ACTIVE / POC ACCEPTANCE PENDING`
>
> 当前进度同步（2026-08-22）：第十八增量已在本地与手动三平台 workflow run [32570025502](https://github.com/cty12356541/llmos/actions/runs/32570025502) 完成 TypeScript/Python 默认 60 秒目标压力（8 轮 × 32 连接、每语言 8 个 fresh fixture session、2048 次调用），Ubuntu/Windows/macOS 全部单行 `LocallyCovered` 且逐字节一致；常规三平台 + MSRV run 32564230619、Pages run 32564230617 亦成功。第十七增量已在 TypeScript/Python conformance 本地完成提交前/后各 3 个固定 seed 的确定性延迟崩溃矩阵与同 key 重启恢复/逐字节 replay；三平台 + MSRV run 32562950737、Pages run 32562950732 均成功（head `6aca122`）。第十六增量已在 TypeScript/Python conformance 本地完成提交前/后 × SIGTERM/SIGKILL 四格信号级崩溃矩阵与同 key 重启恢复/逐字节 replay；三平台 + MSRV run 32448381893、Pages run 32448381900 均成功（commit `3a4a73db`）。第十五增量已在 TypeScript/Python conformance 本地完成 32 个真实 Unix/named-pipe 连接 × 4 轮（每语言 128 个会话）bounded soak；三平台 + MSRV run 32400691280、Pages run 32400691270 均成功。第十四增量已在 TypeScript/Python conformance 本地完成真实 IPC WAL 撕裂尾部截断、进程 kill、清理 `-shm` 后重启恢复与同 key 逐字节 replay；三平台 + MSRV run 32374724436、Pages run 32374724524 均成功。第十三增量已在 TypeScript/Python conformance 本地完成 8 个真实 Unix/named-pipe 并发 caller 的单 row/逐字节 durable record 证明，三平台 + MSRV run 32235500125、Pages run 32235500056 均成功；第十二增量已完成受控 kill-after-commit/restart 同 key 恢复与逐字节 replay，三平台 + MSRV run 32229735359、Pages run 32229735358 均成功；第十一增量已完成 IPC `PowerLossAfter` 静默丢写模型与同 key 恢复，三平台 + MSRV run 32197845869、Pages run 32197845859 均成功；第十增量已完成 IPC `IOERR`/`ENOSPC` typed durability 映射与同 key 恢复，三平台 + MSRV run 32196354141、Schema fuzz smoke run 32196354132、Pages run 32196354259 均成功；第九增量已完成 TakeoverControl 两 caller 并发线性化与单 row 证明，三平台 + MSRV run 32194086430 已通过，Pages run 32194086576 成功；第八增量的 TypeScript/Python payload/response conformance、双连接 replay 与 Windows named-pipe 已由 run 32192662820 三平台通过。
>
> 当前进度同步（2026-08-23）：第十九增量外部 supervisor TS/Python 各 8 trials 在本地 macOS 通过；第二十增量 Semantic coordinator 故障矩阵 9 项、既有 coordinator 4 项、Semantic crate、workspace、Clippy/fmt 全部通过；第二十一增量补上 SystemControl bounded `SabiFailure`/脱敏 envelope 与 Windows named-pipe 成功/重放测试；第二十二增量补上 `handle_for_ipc`、common SABI 三语言终止失败语义和真实 Unix denied-response；第二十三增量补上 Recovery metrics typed catalog/失败短路契约；第二十四增量补上 Semantic pending restart scan 与 `converge_pending` durable-prefix 收敛。Rust workspace、三语言 schema conformance、Clippy/fmt、metrics targeted tests 与 coordinator targeted tests 均通过；本轮三平台 + MSRV Rust CI [32614979438](https://github.com/cty12356541/llmos/actions/runs/32614979438)、Pages [32614979403](https://github.com/cty12356541/llmos/actions/runs/32614979403) 与 Schema fuzz smoke [32614979395](https://github.com/cty12356541/llmos/actions/runs/32614979395) 均成功。所有这些切片仍保持 `PARTIAL_PASS`，不改变真实 Capability authority、Principal peer attestation、trusted-clock anti-replay、真实断电或完整跨 authority TaskWriteSet 的未决状态。

> 当前进度同步（2026-08-23 后续六项）：第二十五增量的 `TakeoverControl::handle_for_ipc` 已接入普通 duplex/Unix 拒绝 caller；第二十六增量以 single health snapshot 与 lifecycle/counter/gauge failure matrix 将 metrics 专属测试补至 3 项；第二十七增量补上 SystemControl recovery metrics 的 Python/TypeScript deterministic golden；第二十八增量补上 mixed Effect + Semantic `converge_pending` restart convergence；第二十九增量补上 mixed Effect + Semantic 三故障边界重启收敛；第三十增量补上双 Artifact publication receipt 的 pending restart scan。以上历史增量基线为 `3d274ab`；当前代码已推进到 `a9f5afe` 并与 `origin/main` 对齐，进度单仍保持 `IN_PROGRESS / PARTIAL_PASS`，具体 metrics exporter、真实 Capability/Principal/trusted-clock 与完整 TaskWriteSet 仍未决。

> 最后更新（当前检查点）：2026-09-13（波次 26 统一恢复面登记；代码 HEAD 基线 `2b51d28`：全量 218 测试二进制 / 1177 passed / 0 failed / 11 ignored，fmt/clippy 双 0，CI 待 push 后触发）；旧的“最后更新：2026-08-23/2026-08-21”检查点行保留为上一检查点历史摘要。
> 最后更新：2026-08-18（本轮六段增量：⓪`B-TASK-008C2G-SUCCESSOR-REGISTRY` successor registry generation/assignment rotation + 新 permit（`nlos-task` 179 全过）；⓪`B-TASK-008C2G-COMPLETION` takeover 完成 + successor 激活（schema v37 + 全签名门 + 9 测试，workspace 440 全过，三平台 CI + MSRV 已通过（run 32115886849））；⓪`B-TASK-008C2G-IPC` TakeoverControl 跨进程签名 barrier 提交服务——schema 第 5 注册 + 新 handler crate + ExactPeerAuthorizer peer 门控 + 错误→SabiFailure 映射表（6+1 测试，workspace 431 全过，三平台 CI + MSRV 已通过（run 32111164855，含 Windows drop 顺序与非 unix 编译缺陷修复））；⓪`B-TASK-008C2G-BARRIER-SIG` 签名写路径 F1–F6 故障注入矩阵 + term-3 反重放不可构造性（7 测试，`nlos-task` 167 全过，三平台 CI + MSRV 已通过（run 32104369935））；①主线 `B-TASK-008C2G-BARRIER-SIG` takeover barrier observation principal 签名验证——identity 新 purpose/验签方法 + task schema v36 signed record，workspace 415 测试全过（404 基线 + 11 新增），clippy/fmt 清洁；②工程风险消除四项（pump 类型化错误 `ca29756`、store-fault clippy 恢复 `9098c53`、CI 缓存/scale-probe/MSRV/dependabot `80f2cef`、TaskStore 迁移链拆分 `458bd57`）——两段增量连同其前的 `8a7264e`（resource finalize 矩阵）已推送 origin/main 并通过三平台 + MSRV 1.97 CI（[run 32099012698](https://github.com/cty12356541/llmos/actions/runs/32099012698)），Pages 部署成功（run 32099012849）；此前 `B-RESOURCE-005` finalize/refund 双重记账与 `B-TASK-008C2G-FAULT` 系列故障矩阵保持有效，其中 takeover/lease-binding 两轮矩阵三平台 CI（run 31962738904 / 31963113968）已通过；schema v35 barrier digest 至 v27 起的 lease/takeover 表组、`B-TASK-008C2G-SEM` Semantic publication consumer、schema v25、nested receipt、本地混合 Effect + Semantic v3 终结 hook、slot/Receipt-bound success proof，以及 `B-TASK-008C2G-COORD` Semantic-only 跨 authority restart coordinator 增量保持有效）
>
> 本次增量（历史摘要）：`B-RESOURCE-003` 已补上 strict ACTIVE Reservation consume high-water 与 immutable ConsumptionReceipt；`B-SEMANTIC-003` 已补上 Semantic admission outbox 的 owner-consistent transport 回读；`B-RESOURCE-002` 已补上 ACTIVE Reservation activation receipt 的 owner 回读与重启 replay；`B-TASK-008C2G-RES`、`B-TASK-008C2G-ART` 与 `B-TASK-008C2G-PROCESS` 已补上 Resource Reservation / Artifact head / Process binding 的 permit 前 owner 复核；`B-TASK-008C2G-OP` 已补上 Operation endpoint 的 TaskWriteSet/participant registry 接线、schema v24 迁移与 permit 前 owner 复核；其中 Semantic publication receipt ownership 已由后续 ADR-0006 取代。
>
> 状态更正（2026-08-16）：用户已选择 ADR-0006 候选 1；`B-SEMANTIC-005` 已完成 SemanticAuthority publication receipt producer。当前下一门改为 TaskAuthority consumer 与 nested `TaskCommitReceipt.semantic_publications` 接线。上方“仍待 authority ownership 决策”仅是 2026-08-15 的历史摘要，现由 ADR-0006 取代。
>
> 状态更正（2026-08-16，Task consumer）：`B-TASK-008C2G-SEM` 已完成 TaskAuthority Semantic publication plan/owner receipt consumer、schema v25、READY/finalize 与 nested `SemanticTaskCommitReceipt.semantic_publications`；随后补上含 Effect slot 的 v3 同事务混合终结 hook。跨 authority coordinator/recovery 与完整 TaskWriteSet 仍保持未完成。
>
> 权威用途：这是阶段 B 工作项、实现事实、验证证据和下一验收门的唯一汇总入口。它不替代 v0.5 架构规范、ADR 或 Evidence；每一项状态都必须能下钻到这些权威对象。

## 1. 阶段目标

阶段 B 要把 NLOS 从设计地基推进到可运行的单机通用应用平台，至少贯通：

```text
Application
  → Task / TaskPlan
  → Process / AgentInstance / ExecutionFiber
  → async Operation
  → durable Receipt / Artifact
  → cancel / crash recovery
  → CLI / GUI / NL 共用 ControlCommand
```

阶段 B 不是“已经完成的产品版本”。在 `ROAD-B-001` 至 `ROAD-B-006` 的退出门全部取得足够 Evidence 前，不得声称已经具备 Windows/macOS 级完整系统能力，也不得把局部 PoC 外推成 PID 级 Agent 容量。

## 2. 状态语义

| 状态 | 含义 |
|---|---|
| `DONE` | 工作项实现、验证、Evidence 和文档同步完成；不等于阶段退出 |
| `PARTIAL_PASS` | 局部原型和指定测试通过，但仍有明确验收缺口 |
| `IN_PROGRESS` | 已开始实现，尚未形成可独立验收结果 |
| `READY` | 边界、依赖和验收条件已具备，可以开始实现 |
| `BLOCKED` | 有明确阻塞原因，需要外部决定或前置能力 |
| `NOT_STARTED` | 尚未开始 |

证据等级沿用 v0.5 的 H0–H8；本表不把状态名当作生产保证。`PARTIAL_PASS` 只能声称 Evidence 覆盖的局部范围。

## 3. 当前工作包总览

| ID | 工作包 | 当前状态 | 实现/证据 | 主要未决项 |
|---|---|---|---|---|
| `B-MGMT` | 最高目标、v0.5 规范、渐进式披露、CRUD、原子提交规则 | `DONE` | [项目管理机制](./README.md)、[知识规则](./project-knowledge-progressive-disclosure.md) | claims/risk/evidence 机器台账仍待建立 |
| `B-TYPES` | Rust workspace 与稳定 nominal ID / Generation / CancelEpoch | `DONE` | `crates/nlos-types`；`ADR-0001`；[B-TASK-006P](../evidence/stage-b/b-task-006p-shared-nominal-identity-spine.md) 扩展 TaskWriteSet 共享 identity spine | public schema 已定 v1-beta 通道冻结（[ADR-0014](./adrs/0014-schema-channel-freeze-v1-beta.md)，additive-only）；生成约束冻结标记写入 REGISTRY 属后续实现切片 |
| `B-IDENTITY` | Principal、ControlDomain、版本化 identity snapshot 与 signing key authority | `IN_PROGRESS` | [B-IDENTITY-001](../evidence/stage-b/b-identity-001-principal-key-authority.md)：authority-assigned identity、Ed25519 key validity/revocation、Semantic signature verification PARTIAL PASS；[B-IDENTITY-002](../evidence/stage-b/b-identity-002-key-rotation.md)：signing-key rotation 最小前缀 + kill-window 故障矩阵（commit `9777031`）PARTIAL PASS；[B-IDENTITY-003](../evidence/stage-b/b-identity-003-custody.md)：trusted-local key custody 最小前缀（commit `2a607b5`）PARTIAL PASS；[B-IDENTITY-004](../evidence/stage-b/b-identity-004-session-ingress.md)：trusted-local session ingress 最小前缀（commit `281871d`）+ **session count 读回**（commit `46286e5`，W20-I）PARTIAL PASS | 多 Principal domain merge/split、HSM/跨机 session、attestation ingress 扩展、grace-period 双签、三平台 CI/真实掉电 |
| `B-CAPABILITY` | Capability issue、attenuation、delegation、revoke 与 reference monitor | `IN_PROGRESS` | [B-CAPABILITY-001](../evidence/stage-b/b-capability-001-durable-attenuation-authority.md)：durable root issue/delegation Receipt、全维衰减、generation/ancestor fence、verified-signer Semantic authorization PARTIAL PASS；[B-CAPABILITY-002](../evidence/stage-b/b-capability-002-call-limit-ledger.md)：call-limit 消耗账本 PARTIAL PASS；[B-CAPABILITY-003](../evidence/stage-b/b-capability-003-namespace-hierarchy.md)：Namespace zero-padded 前缀子树 narrowing PARTIAL PASS；[B-CAPABILITY-004](../evidence/stage-b/b-capability-004-fault-matrix.md)：kill-window 故障矩阵最小前缀（issue/delegate/consume 四窗，commit `349fe9d`）PARTIAL PASS | 跨进程认证入口、通用 object/right registry、kill-9/torn-WAL/revoke 扩展窗、authority 侧 Namespace 派生 API |
| `B-SEMANTIC` | canonical SemanticEvent、签名、lineage、Admission/Durability 与 authority view | `IN_PROGRESS` | [B-SEMANTIC-001](../evidence/stage-b/b-semantic-001-durable-assertion-admission.md)：durable Assertion；[B-SEMANTIC-002A](../evidence/stage-b/b-semantic-002a-canonical-intent-spec-body.md)：canonical IntentSpec identity；[B-SEMANTIC-002B](../evidence/stage-b/b-semantic-002b-durable-spec-event-admission.md)：durable signed SpecEvent admission/migration；[B-SEMANTIC-003](../evidence/stage-b/b-semantic-003-outbox-owner-readback.md)：admission outbox owner-consistent transport readback；[B-SEMANTIC-004](../evidence/stage-b/b-semantic-004-outbox-ack-writer.md)：owner-bound monotonic transport ACK；[B-SEMANTIC-006](../evidence/stage-b/b-semantic-006-judgment-verification-retraction.md)：Judgment/Verification/Retraction admission PARTIAL PASS；[B-SEMANTIC-007](../evidence/stage-b/b-semantic-007-declassification.md)：declassification receipt 最小前缀 PARTIAL PASS；[B-SEMANTIC-008](../evidence/stage-b/b-semantic-008-trust-view.md)：只读 Trust View 最小前缀（`inspect_trust_view`，commit `0092707`）+ **retraction 观察**（`TrustViewSnapshot.retracted`/`retraction`，commit `43a95f3`，W21-S）PARTIAL PASS；[B-SEMANTIC-009](../evidence/stage-b/b-semantic-009-fault-matrix.md)：admission kill-window 故障矩阵最小前缀（Assertion/Judgment 四窗，commit `5c8f2de`）PARTIAL PASS；[B-TASK-007B1](../evidence/stage-b/b-task-007b1-authority-endpoint-proofs.md)：authority-assigned admission endpoint proof PARTIAL PASS | batch DAG、TrustPolicy/Gate/vector checkpoint、跨进程 endpoint 签名/attestation、declassification policy 解引用与 Spec/Judgment 路径、kill-9/torn-WAL 扩展窗 |
| `B-PARTICIPANT` | TaskAuthority participant registry generation/root/freeze 与 endpoint proof | `IN_PROGRESS` | [B-TASK-007A](../evidence/stage-b/b-task-007a-self-participant-registry.md)：TaskStore self/freeze；[B-TASK-007B1/007B2](../evidence/stage-b/b-task-007b2-verified-participant-registration.md)：Artifact/Semantic proof + registration；[B-TASK-007C1/007C2](../evidence/stage-b/b-task-007c2-verified-resource-registration.md)：Driver/Resource proof + registration；[B-TASK-007D1](../evidence/stage-b/b-task-007d1-participant-binding-propagation.md)：EffectPermit/Task Receipt binding + online revalidation；[B-TASK-008C2G-OP](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md)：Operation proof registration + per-effect TaskWriteSet binding PARTIAL PASS；[B-OP-FENCE-002](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md)：owner-bound durable prepare→activate/restart replay PARTIAL PASS | Channel endpoint、跨 authority/TaskWriteSet activation、takeover/adoption coverage、fault matrix |
| `B-RUNTIME` | RuntimeAdapter 与 Tokio 有界 Fiber runtime | `PARTIAL_PASS` | [ADR-0001](./adrs/0001-stage-b-core-language-and-runtime.md)、[PoC-0001](../evidence/stage-b/poc-0001-tokio-fiber-runtime.md)、[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md)：100K fiber、cancel/late-callback、structured join/detach、Activation meter（commit `c3b2a10`）、阻塞 I/O 负向（§6.7，`9b262f3`）、**`backpressure_wait`/`suspended` 生命周期**（§6.8，commit `2332ce7`）、**Activation meter 规模探针骨架**（§6.9，`24001d0`）+ **探针 race-free 修复**（commit `8d98b78`）+ **10K/100K activation-meter ignore 探针实跑**（§6.9.3–§6.9.4，commit `a82cd5b`/`2236e26`）+ **lifecycle 10K backpressure/suspended 探针**（§6.10，commit `8425be7`，W19-006）+ **lifecycle 100K 探针实跑**（§6.11，commit `aa71d6c`，W20-006）+ **lifecycle meter aggregate inspect 前缀**（§6.12，commit `ba9e3c9`，W21-006）PARTIAL PASS；[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md) process crash propagation + runtime terminal 门 + **platform kill 合同层**（process `89b14a5`）+ **AlreadyTerminated + inspect 读回**（commit `0ca7251`，W19-P）+ **POSIX platform kill 最小前缀**（commit `207ddd2`，W20-P）+ **Windows platform kill adapter 前缀**（`WindowsPlatformKillAdapter` taskkill /F/T，commit `1a8baea`，W21-P）PARTIAL PASS | wake latency/fairness、runtime 侧 fiber 批量 cancel 联动、跨平台 supervisor spawn/suspend/kill、完整 BirthDecision |
| `B-OP-FENCE` | Operation 状态机、callback identity、cancel/generation fence | `PARTIAL_PASS` | [PoC-0002](../evidence/stage-b/poc-0002-operation-callback-fence.md)；[B-OP-FENCE-002](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md)：owner-derived endpoint proof/readback + durable prepare→activate/restart replay；[B-TASK-008C2G-OP](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md)：TaskWriteSet/participant registry 接线 PARTIAL PASS | 跨 authority/TaskWriteSet activation、Driver authentication、EffectPermit completion、progress/stream callback、Channel endpoint；Tokio wake 集成已随 `B-OUTBOX`（PoC-0004）补齐 |
| `B-STORE` | SQLite WAL/FULL Operation authority、恢复、Outbox、durable dedup/result | `PARTIAL_PASS` | [ADR-0002](./adrs/0002-stage-b-sqlite-operation-authority.md)、[PoC-0003](../evidence/stage-b/poc-0003-sqlite-operation-authority.md)、[B-SCHEMA-010](../evidence/stage-b/b-schema-010-durable-idempotency-result.md)、[B-SCHEMA-011](../evidence/stage-b/b-schema-011-durable-idempotency-ipc.md)、[B-SCHEMA-012](../evidence/stage-b/b-schema-012-deadline-cancel-state-machine.md)、[B-SCHEMA-013](../evidence/stage-b/b-schema-013-operation-control-timer-worker.md)；F1–F7、authority、真实重连、server restart、durable no-effect 与 cancel epoch CAS 已验证 | 100K 逐条生产写入、真实硬件掉电/更多文件系统仍超出当前证据 |
| `B-OUTBOX` | Durable Outbox → Tokio Fiber wake/reconcile consumer | `DONE` | [PoC-0004](../evidence/stage-b/poc-0004-outbox-wake-consumer.md)；本提交及评审后 remediation 提交（hash 见 git log 与 commit receipt） | durable wait registry/fiber rehydration 归 `B-PROCESS`/Slice K；此前移交 `B-STORE-FAULT` 的 F1–F7 已全部通过。2026-08-01 remediation：评审指出的 pump 错误路径可观测性（失败计数/根因/有上限退避/Faulted 终态）、drain panic 防护、shutdown 终态语义与 wake 重缓冲已补齐并各有测试。2026-08-01 复验残余（非阻塞，详见 PoC-0004 §8.4）：持久 apply 失败（`stopped_at` 路径）暂无 health 信号 → 后续 observability 项；`Faulted` 恢复依赖外部监督 → `B-PROCESS`；`PumpHealth.last_error` 跨 IPC 边界需脱敏 → `B-CONTROL`/`B-SCHEMA`；`Buffered` 驻留仅随 fiber 终态清理 → `B-PROCESS`/Slice K |
| `B-STORE-FAULT` | SQLite fault-injection：kill-9、torn-write、disk-full、checkpoint/backup、migration、长读事务、100K metadata、跨平台 | `DONE` | [PoC-0003 F1–F7 增量证据](../evidence/stage-b/poc-0003-sqlite-operation-authority.md)；[三平台 CI run 30714584445](https://github.com/cty12356541/llmos/actions/runs/30714584445) | 100K 逐条生产写入、真实硬件掉电/更多文件系统保留为扩展 Evidence，不阻塞本工作包 |
| `B-SCHEMA` | Protobuf/CBOR、golden vector、版本演进和本地 typed IPC | `IN_PROGRESS` | [ADR-0003](./adrs/0003-stage-b-idl-and-canonical-encoding.md)、[B-SCHEMA-001](../evidence/stage-b/b-schema-001-protobuf-envelope.md)、[B-SCHEMA-002](../evidence/stage-b/b-schema-002-cross-language-generation.md)、[B-SCHEMA-003](../evidence/stage-b/b-schema-003-deterministic-cbor.md)、[B-SCHEMA-004](../evidence/stage-b/b-schema-004-schema-fuzz-smoke.md)、[B-SCHEMA-005](../evidence/stage-b/b-schema-005-local-typed-ipc.md)、[B-SCHEMA-006](../evidence/stage-b/b-schema-006-typescript-python-ipc-clients.md)、[B-SCHEMA-007](../evidence/stage-b/b-schema-007-service-directory-negotiation.md)、[B-SCHEMA-008](../evidence/stage-b/b-schema-008-cross-language-directory-chain.md)、[B-SCHEMA-009](../evidence/stage-b/b-schema-009-common-sabi-semantics.md)、[B-SCHEMA-010](../evidence/stage-b/b-schema-010-durable-idempotency-result.md)、[B-SCHEMA-011](../evidence/stage-b/b-schema-011-durable-idempotency-ipc.md)、[B-SCHEMA-012](../evidence/stage-b/b-schema-012-deadline-cancel-state-machine.md)、[B-SCHEMA-013](../evidence/stage-b/b-schema-013-operation-control-timer-worker.md)、[三平台 reconnect run 30740180511](https://github.com/cty12356541/llmos/actions/runs/30740180511)、[三平台 restart run 30741046472](https://github.com/cty12356541/llmos/actions/runs/30741046472)、[三平台 deadline/cancel run 30741733804](https://github.com/cty12356541/llmos/actions/runs/30741733804)、[三平台 OperationControl run 30743421174](https://github.com/cty12356541/llmos/actions/runs/30743421174)、[fuzz run 30743421200](https://github.com/cty12356541/llmos/actions/runs/30743421200)、[B-SCHEMA-014](../evidence/stage-b/b-schema-014-system-control-recovery-contract.md)：typed/sanitized SystemControl recovery contract PARTIAL PASS；`schema/`、`gen/`、`sdk/`、`crates/nlos-schema`、`crates/nlos-service-directory`、`crates/nlos-canonical`、`crates/nlos-ipc`、`fuzz/` | Namespace bootstrap authority、生产目录 watch/lease/rebind、持久 deadline queue/restart recovery、Receipt authority、双向 peer auth、Python Proactor 稳定 profile、CBOR 跨语言、长期 fuzz、actual signing |
| `B-TASK-006L` | SystemControl recovery handler、bounded rejection 与 Windows local IPC | `PARTIAL_PASS` | [B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md)：TaskAuthority/ServiceDirectory/Unix handler、`handle_for_ipc` typed rejection、Unix denied-response evidence、Windows named-pipe success/replay；本轮三平台 + MSRV Rust CI [32614979438](https://github.com/cty12356541/llmos/actions/runs/32614979438)、Pages [32614979403](https://github.com/cty12356541/llmos/actions/runs/32614979403) 与 Schema fuzz smoke [32614979395](https://github.com/cty12356541/llmos/actions/runs/32614979395) 已成功 | 认证模型已定：签名贯穿 + AuthorityClock（[ADR-0011](./adrs/0011-ipc-principal-auth-signature-passthrough.md)）；实现与三平台验证未决、metrics exporter、多入口 parity、全量生产 IPC caller 迁移。第五十九增量落地握手最小前缀（commit `b0badd5`，evidence §追加）：challenge-response + nonce 一次性注册表 + channel binding 服务端本地对照，`nlos.sabi.PrincipalHandshake` 入 REGISTRY 第 7 项（additive，冻结 6 项零字节改动）+ golden + 三语言生成物同步，真实 Unix socket roundtrip 7 项测试；AuthorityClock 独立落地为 [B-CLOCK-001](../evidence/stage-b/b-clock-001-authority-clock.md)（nlos-clock 单调水位 + 7 项故障矩阵，commit `57e6197`）。遗留：三服务 authorizer 接线、validity 接 AuthorityClock、跨 Principal 端到端。第六十增量（2026-08-30）三服务认证入口全部落地（SystemControl `d005f15` / WaitControl `8d3da50` / TakeoverControl `885ef23`，各自 opt-in feature、真 Unix socket 认证 roundtrip + 负路径测试、既有 conformance 路径零改动），validity 经 nlos-clock wall 域 + identity at_clock 变体（`4c1387f`）接入——遗留仅全量生产 caller 迁移与 NL 路径 |
| `B-TASK-006M` | Recovery metrics export contract | `PARTIAL_PASS` | [B-TASK-006M](../evidence/stage-b/b-task-006m-recovery-metrics-export.md)：typed catalog 顺序/稳定名称、单次 live health snapshot、live authority gauges 与 sink failure 短路；metrics 专属 3 项测试（本轮新增 2）；本批三平台 + MSRV Rust CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987)、Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 通过 | 具体 OpenMetrics/ETW/signpost adapter、scrape auth、retention/alert rules、生产 metrics sink |
| `B-SDK-LANG-EVAL` | 官方 SDK 语言集合与 Go/C# 优先兼容评估 | `READY` | [多语言 SDK 支持评估计划](./language-sdk-support-plan.md)；OperationControl 前置切片见 [B-SCHEMA-013](../evidence/stage-b/b-schema-013-operation-control-timer-worker.md) | 2026-08-04 起 Go/C# generation/golden 探针与独立 IPC PoC 后移至 `B-TASK`/EffectPermit 纵切面之后（议题 31/32：第四种语言不能证明核心成立，且不应推动 SABI 在 Task/Effect 语义稳定前过早冻结）；Java/Kotlin、Swift、C/C++ 需求驱动复审；2026-08-29 决策解封：Go/C# golden 探针车道末位排队（触发条件经 ADR-0014 冻结与 Slice K 启动实质满足） |
| `B-SANDBOX` | Wasmtime/WASI 与独立 host Process 隔离对比 | `PARTIAL_PASS`（结论已经 [ADR-0015](./adrs/0015-dual-layer-untrusted-execution-isolation.md) 定案） | [B-SANDBOX-001](../evidence/stage-b/b-sandbox-001-isolation-comparison.md)：exp8 独立实验（wasmtime+wasi 手写 WAT guest + host stress 子进程，nix 零 unsafe）四维实测：fuel 指令级精确 vs rlimit 秒级粒度 vs kill 轮询延迟；wasmtime 页粒度内存拒绝 vs macOS RLIMIT_AS 不强制（实测）；WASI default-deny capability 面收敛 vs 进程全环境继承；trap 恢复 vs 子进程崩溃隔离 | 隔离机制选型已由 [ADR-0015](./adrs/0015-dual-layer-untrusted-execution-isolation.md) 定案（双层隔离：独立 host Process + 进程内 Wasmtime 按信任档分层，candidate 晋升 canonical）；遗留按其复审触发器：单平台 macOS、Linux rlimit 补测、Seatbelt、Component Model/p2 未覆盖 |
| `B-PROCESS` | native Process supervisor 与平台资源/生命周期 adapter | `IN_PROGRESS` | [v0.5 Process 规范](../design/06-架构设计总纲-v0.5.md)；[B-PROCESS-001](../evidence/stage-b/b-process-001-durable-execution-binding-authority.md)：Process/AgentInstance/IsolationDomain durable generation/fence authority PARTIAL PASS；[B-PROCESS-003](../evidence/stage-b/b-process-003-crash-propagation.md)：crash/terminal + 批量 cancel 传播（commit `520cfce`）+ **platform kill 合同层最小前缀**（schema v5、`request_platform_kill` + stub adapter，commit `89b14a5`，3 测试）+ **AlreadyTerminated + inspect 读回**（commit `0ca7251`，W19-P，22 测试）+ **POSIX platform kill 最小前缀**（`PosixPlatformKillAdapter` ProcessId→pid 映射 + SIGTERM，commit `207ddd2`，W20-P，23 测试）+ **Windows platform kill adapter 前缀**（`WindowsPlatformKillAdapter` taskkill /F/T + 非 Windows stub，commit `1a8baea`，W21-P，25 测试）PARTIAL PASS | 完整 BirthDecision、多 authority prepare/activate、macOS/Windows/Linux spawn/suspend/kill、checkpoint、IsolationUnit 与 resource mapping、Windows 实机 platform kill |
| `B-PROCESS-002` | Fiber replay 最小前缀（ADR-0009 事件溯源续跑） | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-process-002-fiber-replay.md)：BindingEventProjection（binding→wait 事件流投影）、ResumableBinding 契约（框架 arming 前 fail-closed 校验）、resume_binding（satisfied/pending/already_woken/cancelled 分桶、幂等重放、durable 零副作用）、SnapshotResumable 占位；nlos-wait `list_waits_for_binding`；新增 fiber_replay 10 项测试，runtime-tokio 55+1 全绿；commit `c5144a8` | 三项设计已定（[ADR-0012](./adrs/0012-fiber-projection-registration-and-entry-snapshot.md)：登记式投影/入口快照/代次借 B-PROCESS-001）；跨进程 replay 认证前提已定（ADR-0011）、实现未决。第五十九增量 ADR-0012 全量落地（commit `1497220`）：channel v3/task v41 binding+fiber 代次列幂等迁移、register_queue_consumption/register_effect_binding 消费侧登记（镜像 register_wait）、BindingEventProjection 扩展投影 effect/queue 事件、SnapshotResumable 转正（入口快照 latest-only + 终态 GC + SnapshotUnavailable 接线）、fiber incarnation CAS + supersede sweep；四 crate 350 测试（新增 effect_fiber_registration/fiber_registration_resume/queue_consumption_registration/fiber_incarnation）；遗留：跨进程 replay、真实掉电、绑定语义解释文档化 |
| `B-RESOURCE` | ResourceAccount、Driver/Device、Reservation 与 activation reference monitor | `IN_PROGRESS` | [B-RESOURCE-001](../evidence/stage-b/b-resource-001-driver-reservation-binding-authority.md)：Driver generation/fence + AVAILABLE→RESERVED→ACTIVE binding + **多维 demand 谓词前缀**（固定三维 cpu_shares/memory_mib/io_weight binding 时逐维 fail-closed，schema v5→v6，commit `43d4014`，W22-R）；[B-RESOURCE-003](../evidence/stage-b/b-resource-003-consumption-high-water.md)：strict ACTIVE consume high-water + immutable ConsumptionReceipt；[B-RESOURCE-004](../evidence/stage-b/b-resource-004-quarantine-freeze.md)：缺少 effect-closed 证明时 QUARANTINED freeze + immutable QuarantineReceipt；[B-RESOURCE-005](../evidence/stage-b/b-resource-005-finalize-refund.md)：effect-closed finalize/refund、故障矩阵与 activation→consume→finalize 重启前缀；[B-TASK-007C1](../evidence/stage-b/b-task-007c1-resource-endpoint-proofs.md)：Driver gateway + Resource/Ledger authority endpoint proofs PARTIAL PASS | Task registry/operation admission 接线、多维 demand、完整 Ledger/risk/rebate、AdmissionPlan、ControllerBinding、真实 enforcement shim 与平台 Device adapter |
| `B-TASK` | TaskPlan/TaskNode、lazy materialization、TaskSnapshot、双 Attempt 唯一提交 | `IN_PROGRESS` | [v0.5 Task 规范](../design/06-架构设计总纲-v0.5.md)；2026-08-04 起为唯一主线工作包（议题 31/32 顺序变更采纳）；既有 B-TASK-001～007D1 证据保持有效；[B-TASK-008A](../evidence/stage-b/b-task-008a-verified-write-set-seal.md)：TaskAuthority 绑定 receipted snapshot、current group/participant registry，并由 ArtifactAuthority 回读 exact artifact heads，持久化 canonical artifact-read/write-set roots；[B-TASK-008B1](../evidence/stage-b/b-task-008b1-process-write-set-binding.md)：ProcessAuthority owner-derived endpoint proof、active Process/AgentInstance/IsolationDomain binding readback 与 participant-registry pre-registration；[B-TASK-008B2](../evidence/stage-b/b-task-008b2-semantic-resource-write-set-binding.md)：Semantic event log/canonical readback、RESERVED Resource Reservation owner readback、endpoint pre-registration 与 schema v16 immutable read children；[B-TASK-008C1](../evidence/stage-b/b-task-008c1-planned-effect-write-set-binding.md)：schema v17 immutable planned-effect children、canonical effect root、sealed-root permit exact binding/replay；[B-TASK-008C2A](../evidence/stage-b/b-task-008c2a-effect-endpoint-binding.md)：schema v18 immutable per-effect owner endpoint proofs、v4 write-set root、OPEN registry pre-registration 与 permit-time frozen membership；[B-TASK-008C2B](../evidence/stage-b/b-task-008c2b-artifact-write-publication-binding.md)：schema v19 Artifact proposed-write declaration、schema v20 separate permit/publication roots、post-permit staging and plan expectation binding；[B-TASK-008C2C](../evidence/stage-b/b-task-008c2c-semantic-append-binding.md)：schema v21 Semantic append declaration、target scope 与直接 Durable AdmissionReceipt owner readback、append root/permit binding；[B-TASK-008C2D](../evidence/stage-b/b-task-008c2d-semantic-durability-observation.md)：schema v22 可选 DurabilityReceipt owner readback、append-root v2 与 direct-Durable 兼容 PARTIAL PASS；[B-TASK-008C2E](../evidence/stage-b/b-task-008c2e-semantic-finalization-guard.md)：Issued permit 终结前重新读取 Semantic event/Admission/Durability owner proofs，并保持 terminal replay 不访问 owner；[B-TASK-008C2F](../evidence/stage-b/b-task-008c2f-semantic-admission-policy-binding.md)：schema v23 expected admission-policy owner readback、append-root v3 与历史 NULL 迁移；[B-TASK-008C2G-OP](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md)：schema v24 Operation endpoint/participant registry 接线、seal/permit owner revalidation PARTIAL PASS；[B-OP-FENCE-002](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md)：Operation owner prepare→activate/restart replay PARTIAL PASS | Semantic checkpoint producer/publication receipt/final TaskCommitReceipt、完整 Artifact publication receipt consumption/TaskCommitReceipt 接线、Resource/Operation/Channel 跨 authority lifecycle、legacy no-seal planned-effect path 收敛与完整 TaskWriteSet 仍未实现；本切片不等同于 complete TaskWriteSet |
| `B-TASK-008C2G-RES` | Resource Reservation permit 前 owner 复核 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-resource-permit-owner-revalidation.md) | Resource activation/consume/finalize、publication receipt 与跨 authority complete 仍未实现 |
| `B-TASK-008C2G-ART` | Artifact head permit 前 owner 复核 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-artifact-permit-owner-revalidation.md) | Artifact staging/publication receipt consumption 与统一 TaskCommitReceipt 接线仍未实现 |
| `B-TASK-008C2G-PROCESS` | Process binding permit 前 owner 复核 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-process-permit-owner-revalidation.md) | Process rotation/跨 authority prepare→activate 与 Operation/Channel linkage 仍未实现 |
| `B-TASK-008C2G-OP` | Operation endpoint TaskWriteSet / participant registry 接线 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md)：schema v24、owner proof registration、per-effect seal 与 permit 前复核；Operation owner 生命周期证据见 [B-OP-FENCE-002](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md) | 跨 authority/TaskWriteSet prepare→activate/dispatch、跨进程认证、Channel endpoint、统一 TaskCommitReceipt 与完整 TaskWriteSet 仍未实现 |
| `B-RESOURCE-002` | Resource activation receipt owner 回读 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-resource-002-activation-receipt-readback.md) | Task 消费/统一 receipt、CLOSING/UNCERTAIN 与跨 authority lifecycle 仍未实现；strict consume high-water 见 B-RESOURCE-003，finalize/refund 见 B-RESOURCE-005 |
| `B-SEMANTIC-003` | Semantic admission outbox owner 回读 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-semantic-003-outbox-owner-readback.md) | 跨进程 consumer/ACK、checkpoint/publication receipt 与 TaskCommitReceipt 接线仍未实现；owner ACK writer 见 B-SEMANTIC-004 |
| `B-SEMANTIC-004` | Semantic outbox owner ACK writer | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-semantic-004-outbox-ack-writer.md) | 跨进程 consumer 认证/租约、checkpoint/publication receipt 与 TaskCommitReceipt 接线仍未实现 |
| `B-SEMANTIC-005` | Semantic publication receipt producer | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-semantic-005-publication-receipt-producer.md)；[ADR-0006](./adrs/0006-semantic-publication-receipt-owner.md) | Task consumer 已由 B-TASK-008C2G-SEM 接线；跨 authority prepare/consume/recovery、Trust View/vector checkpoint 与多 Cell 仍未实现 |
| `B-TASK-008C2G-SEM` | TaskAuthority Semantic publication consumer 与混合终结 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-semantic-publication-consumer.md) | 单节点 TaskAuthority 内混合 Effect + Semantic v3 终结与 slot/Receipt-bound success proof 已接线；跨 authority coordinator/recovery、外部 provider proof/attestation、Trust View/vector checkpoint、多 Cell 与完整 TaskWriteSet 仍未实现 |
| `B-TASK-008C2G-COORD` | Semantic publication cross-authority restart coordinator | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md)；[B-TASK-008C2G-FAULT](../evidence/stage-b/b-task-008c2g-takeover-fault-matrix.md)：schema v27–v35 lease/takeover 表组 F1–F4 故障注入矩阵（kill-9 中断/commit 后崩溃/IoErr/ENOSPC/静默丢写与 WAL 撕裂尾部/解除后继续）；[B-TASK-008C2G-SUCCESSOR-REGISTRY](../evidence/stage-b/b-task-008c2g-successor-registry.md)：successor registry generation/assignment rotation + 新 permit；[B-TASK-008C2G-CROSS-TERM-ADOPTION](../evidence/stage-b/b-task-008c2g-cross-term-adoption.md)：schema v38 旧 permit adoption | schema v26 mixed finalize envelope、单机 bounded convergence、本地 slot/Receipt-bound proof binding、schema v27 durable lease/term/fencing、schema v28 opt-in CommitPermit/terminal binding、schema v29 same-term adoption/reconcile lease guard、schema v30 immutable local `FROZEN_FOR_TAKEOVER` fence receipt/exact local root、schema v31 lease-bound local assignment baseline、schema v32 pending takeover receipt prefix、schema v33 per-endpoint barrier observation、schema v34 canonical exact-fence member manifest、schema v35 barrier digest、schema v37 completion 与 successor assignment 激活、successor registry local reopen、schema v38 cross-term adoption 核心 reconcile/close/v3 terminal 已接线；NLOS principal→participant 授权绑定、远端 barrier/物理 cleanup 证明、Artifact/Semantic high-level 跨 term、rotation 专属故障矩阵、外部 provider proof/attestation、Trust View/vector checkpoint、多 Cell 与完整 TaskWriteSet 仍未实现 |
| `B-TASK-008C2G-IPC-CONFORMANCE` | TakeoverControl TypeScript/Python payload conformance 与 Windows named-pipe handler round-trip | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md)：feature-gated handler、两语言生成 payload、verified Receipt/signer 回读与第二连接 durable replay；三平台 + MSRV run 32192662820 已过，Pages run 32192662841 成功 | 并发、fault、受控 crash/restart 与 bounded high-connection soak 已由后续独立行拆出；长时真实 soak、Capability authorizer、principal-level peer attestation、长期 SDK packaging 仍未实现 |
| `B-TASK-008C2G-IPC-CONCURRENCY` | TakeoverControl 多 caller 并发线性化 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.92：两个独立 duplex caller 并行提交同一 signed observation，单 durable row、verified record 等值、coverage `LocallyCovered`；本地 7 项通过，三平台 + MSRV run 32194086430 已过，Pages run 32194086576 成功 | 分钟级长时真实端点 soak、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-FAULT-MAPPING` | TakeoverControl IPC 故障映射与同 key 恢复 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.93：fault VFS `IOERR`/`ENOSPC` → typed `DURABILITY + RETRY_SAME_IDEMPOTENCY_KEY`，失败无 durable row，解除后同 key 恢复为 signed/`LocallyCovered` 单行；本地 9 项、workspace 447 项、feature clippy/fmt 通过；三平台 + MSRV run [32196354141](https://github.com/cty12356541/llmos/actions/runs/32196354141)、Schema fuzz smoke run [32196354132](https://github.com/cty12356541/llmos/actions/runs/32196354132)、Pages run [32196354259](https://github.com/cty12356541/llmos/actions/runs/32196354259) 成功 | 长时/高数量连接压力、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-POWERLOSS` | TakeoverControl IPC 静默丢写恢复 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.94：`PowerLossAfter { 0 }` 下 handler 返回的幻影 record 在 authority 重开后不可见，coverage 回到 `Partial`，同 key 重做恢复单行 signed/`LocallyCovered`；本地 10 项、workspace 448 项、feature clippy/fmt 通过；三平台 + MSRV run [32197845869](https://github.com/cty12356541/llmos/actions/runs/32197845869)、Pages run [32197845859](https://github.com/cty12356541/llmos/actions/runs/32197845859) 成功 | 真实断电、长时/高数量连接压力、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-CRASH-RESTART` | TakeoverControl 提交后进程崩溃/重启恢复 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.95：服务端 commit 后发出 `COMMIT_READY` 并暂停，TypeScript/Python 客户端 kill 进程，再以同一 authority/identity 数据和同一 request/idempotency key 重启；恢复为单行 durable signed record，后续 replay 逐字节一致；本地 10 项、workspace 448 项、两语言 conformance、schema lint/generation/typecheck、feature clippy/fmt 通过；三平台 + MSRV run [32229735359](https://github.com/cty12356541/llmos/actions/runs/32229735359)、Pages run [32229735358](https://github.com/cty12356541/llmos/actions/runs/32229735358) 成功 | 真实断电、随机/信号级崩溃矩阵、长时/高数量连接压力、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-MULTI-CONNECTION` | TakeoverControl 真实 Unix/named-pipe 多连接压力 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.96：连接数受限 2–32；TypeScript/Python 各以 8 个真实端点 caller 并发提交不同 request/correlation/caller identity、同一 idempotency key，所有 durable signed record 逐字节一致，最终单 row/`LocallyCovered`；本地 10 项、workspace 448 项、两语言 conformance、schema lint/generation/typecheck、feature clippy/fmt 通过；三平台 + MSRV run [32235500125](https://github.com/cty12356541/llmos/actions/runs/32235500125)、Pages run [32235500056](https://github.com/cty12356541/llmos/actions/runs/32235500056) 成功 | 分钟级长时连接 soak、随机/信号级崩溃矩阵、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-WAL-TAIL` | TakeoverControl IPC WAL 撕裂尾部恢复 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.97：测试专用 server 在 commit 后截断最后 WAL commit frame，TS/Python kill、清理 `-shm` 后重启，恢复丢弃不完整尾部，同一 request/idempotency key 重做为单行 signed/`LocallyCovered` 且 replay 逐字节一致；本地编译、schema typecheck、两语言 conformance 通过；三平台 + MSRV run [32374724436](https://github.com/cty12356541/llmos/actions/runs/32374724436)、Pages run [32374724524](https://github.com/cty12356541/llmos/actions/runs/32374724524) 成功 | 真实断电、随机/信号级崩溃矩阵、分钟级长时连接 soak、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-HIGH-CONNECTION-SOAK` | TakeoverControl 32 连接 × 4 轮 bounded soak | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.98：TS/Python 各 32 个真实 Unix/named-pipe 连接，保持连接后连续 4 轮并发提交（每语言 128 会话），durable record 逐字节一致，最终单 row/`LocallyCovered`；本地 feature/workspace/schema/conformance/clippy/fmt 通过；三平台 + MSRV run [32400691280](https://github.com/cty12356541/llmos/actions/runs/32400691280)、Pages run [32400691270](https://github.com/cty12356541/llmos/actions/runs/32400691270) 成功 | 分钟级/长时连接 soak、随机/信号级崩溃矩阵、真实断电、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-SIGNAL-CRASH-MATRIX` | TakeoverControl 提交前/后 × SIGTERM/SIGKILL 信号级崩溃矩阵 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §4.99：测试专用 server 以 `NLOS_TAKEOVER_CONTROL_HOLD_BEFORE_COMMIT`/`HOLD_AFTER_COMMIT` 在 durable commit 前/后暂停并发出 `PRE_COMMIT_READY`/`COMMIT_READY`；TS/Python 镜像跑 pre-term/pre-force/post-term/post-force 四格，每格信号杀死进程后以同一 authority/identity 与同一 request/idempotency key 重启，恢复为单行 signed/`LocallyCovered` 且 replay 逐字节一致；本地 workspace 448 项（2 ignored）、schema lint/check-generated/typecheck、两语言 conformance、clippy/fmt 通过；三平台 + MSRV run [32448381893](https://github.com/cty12356541/llmos/actions/runs/32448381893)、Pages run [32448381900](https://github.com/cty12356541/llmos/actions/runs/32448381900) 成功 | 随机时刻进程崩溃、分钟级/长时连接 soak、真实断电、时间窗 anti-replay、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-RANDOM-CRASH-MATRIX` | TakeoverControl 提交前/后固定 seed 延迟崩溃矩阵 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.1：server 以 `NLOS_TAKEOVER_CONTROL_RANDOM_CRASH_PHASE`/`RANDOM_CRASH_SEED` 派生 40–160ms 确定性延迟；TS/Python 各覆盖 before/after 三个 seed，在 marker 后首三分之一延迟处以 Unix SIGTERM/SIGKILL（Windows force 场景退化为 SIGTERM）终止，重启同 key 后验证单行 signed/`LocallyCovered` 与逐字节 replay；本地 feature check/clippy/fmt、schema typecheck、两语言 conformance 通过；三平台 + MSRV run [32562950737](https://github.com/cty12356541/llmos/actions/runs/32562950737)、Pages run [32562950732](https://github.com/cty12356541/llmos/actions/runs/32562950732) 成功（head `6aca122`） | 随机外部时刻注入、分钟级/长时连接 soak、真实断电、时间窗 anti-replay、真实 Capability authorizer、principal-level peer attestation 仍未实现 |
| `B-TASK-008C2G-IPC-LONG-SOAK` | TakeoverControl 分钟级长时 IPC soak | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.2：TS/Python 独立入口默认各运行 60 秒目标压力、8 轮、32 个真实 Unix/named-pipe 连接；每语言 8 个 fresh fixture session、2048 次调用，所有 response context/原始 payload 逐字节一致，server 最终单行 `LocallyCovered`；手动三平台 workflow run [32570025502](https://github.com/cty12356541/llmos/actions/runs/32570025502) 的 Ubuntu/Windows/macOS 全部成功，常规三平台 + MSRV/Pages 亦成功 | 随机外部时刻注入、真实断电、时间窗 anti-replay、真实 Capability authorizer、principal-level peer attestation 与长期 SDK facade 仍未实现 |
| `B-TASK-008C2G-IPC-EXTERNAL-TIMING-KILL` | TakeoverControl IPC 外部 supervisor CSPRNG 时序终止 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.3：TS/Python 客户端不设置 server crash hook，采样 0–64ms 外部终止时序，交替 SIGTERM/SIGKILL 后以同 key 重启，macOS 本地各 8 trials 均单行 signed/`LocallyCovered`、replay byte-equal | 三平台手动 workflow 尚待本提交后运行；不等同具体 commit phase、真实断电、trusted-clock anti-replay、真实 Capability authorizer 或 Principal peer attestation |
| `B-TASK-008C2G-IPC-TYPED-ADAPTER` | TakeoverControl `handle_for_ipc` typed failure adapter 与普通 caller 迁移 | `PARTIAL_PASS` | [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md) §5.4：普通 duplex 与 Unix 拒绝 caller 统一 failure envelope，未知方法保留 context 并返回 `NOT_SUPPORTED + DO_NOT_RETRY`；conformance server 为 crash-hook outcome 保留 `Result` 分支；本地 10 项与 feature check/clippy/fmt 通过 | 全量生产 caller 迁移、真实 Capability authorizer、Principal-level peer attestation、trusted-clock anti-replay 仍未实现 |
| `B-TASK-008C2G-COORD-SEM-FAULT-1` | Semantic publication coordinator 故障前缀/重启矩阵 | `PARTIAL_PASS` | [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.1：9 项本地测试覆盖 owner `IOERR`/`ENOSPC`、`PowerLossAfter`、WAL 撕裂、Task consumer 写失败与 READY 后 finalize 写失败；恢复保持 durable prefix、单 publication receipt 与单 TaskCommitReceipt | 当前只有本地 SQLite/VFS 证据；真实硬件掉电、跨机器原子提交、三平台复验、外部 provider proof/attestation、Trust View/vector checkpoint 与完整 TaskWriteSet 仍未实现 |
| `B-TASK-008C2G-COORD-SEM-MIXED-RESTART` | Mixed Effect + Semantic pending restart convergence | `PARTIAL_PASS` | [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.3：mixed finalize envelope + Semantic owner publication + optional Effect close 后重开 TaskAuthority，仅调用 `converge_pending` 收敛为单条 TaskCommitReceipt/`FINALIZED`；本地 5 项、targeted Clippy/fmt/diff 通过 | 仍只覆盖单机 bounded recovery，不等同完整 TaskWriteSet、跨 authority 原子提交、外部 provider proof/attestation 或 Trust View/vector checkpoint |
| `B-TASK-008C2G-COORD-SEM-MIXED-FAULT` | Mixed Effect + Semantic fault-prefix/restart matrix | `PARTIAL_PASS` | [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md) §5.4：owner publication、Task consumer receipt consumption、READY 后 terminal finalize 三个 mixed 故障边界；目标 binary 共 7 项（4 baseline + 3 新增），公开 `converge_pending` 重启收敛；Rust cross-platform/MSRV run [32627556597](https://github.com/cty12356541/llmos/actions/runs/32627556597)、Pages [32627556621](https://github.com/cty12356541/llmos/actions/runs/32627556621) 成功 | 仅为本地 SQLite/VFS 故障模型，不等同真实硬件掉电、跨机器原子提交、外部 provider proof/attestation、Trust View/vector checkpoint 或完整 TaskWriteSet |
| `B-TASK-008C2G-COORD-ARTIFACT-RESTART-SCAN` | Artifact publication pending restart scan | `PARTIAL_PASS` | [B-TASK-006E](../evidence/stage-b/b-task-006e-cross-authority-coordinator.md) §6.1–§6.2：两个 owner publication receipt 的正常 pending scan 与第二条 nested receipt 写失败后的多记录 durable-prefix/restart 收敛；共 2 项新增/回归测试，最新基线 `a9f5afe` 的 Rust cross-platform/MSRV run [32629828391](https://github.com/cty12356541/llmos/actions/runs/32629828391)、Pages [32629828373](https://github.com/cty12356541/llmos/actions/runs/32629828373) 成功 | 仍是单机 bounded recovery；更广泛 Artifact/Resource/Operation/Channel 接线、完整 TaskWriteSet、跨机器原子提交与真实掉电仍未实现 |
| `B-TASK-008C2G-CROSS-TERM-ADOPTION` | 旧 quarantined permit 的 successor-term adoption | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-cross-term-adoption.md)：schema v38 独立 immutable receipt、completed takeover/exact fence root/current assignment proof、successor lease 下 reconcile/close/v3 finalize、restart replay | 远端 cleanup/endpoint attestation、Artifact/Semantic high-level 跨 term 与 rotation 专属故障矩阵仍未实现 |
| `B-RESOURCE-003` | Resource strict consume high-water | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-resource-003-consumption-high-water.md) | CLOSING/UNCERTAIN、risk/unknown usage、late rebate 与跨 authority resource/cost receipt 仍未实现；finalize/refund 见 B-RESOURCE-005 |
| `B-RESOURCE-004` | Resource QUARANTINED freeze | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-resource-004-quarantine-freeze.md) | endpoint 签名 final usage proof 与跨 authority resource/cost receipt 仍未实现；QUARANTINED→FINALIZED 证明后解冻与 ACTIVE finalize/refund 均见 B-RESOURCE-005 |
| `B-RESOURCE-005` | Reservation finalize/refund 双重记账结算 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-resource-005-finalize-refund.md)：schema v5 overlay、immutable FinalizationReceipt、`upper_bound - final_usage` 同事务退款、FINALIZED overlay 绑定不可变、QUARANTINED→FINALIZED reconciliation 解冻、finalize 表组 F1–F4 故障矩阵，以及 activation→consume→finalize 跨重启前缀（`9e57694`） | endpoint 签名 proof、risk/rebate ledger、跨 authority resource/cost receipt 与 TaskCommitReceipt resource consumption 接线仍未实现 |
| `B-RESOURCE-006` | Resource cost-receipt 聚合回读 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-resource-006-cost-receipt-aggregate.md)：owner-derived 只读聚合 + finalize kill-window 故障矩阵（IOERR/ENOSPC/PowerLoss/replay storm，commit `0eac704`，零 src 改动）+ **零 consumption 闭合边界**（commit `8b32d82`，§6，activate→finalize 无 consume 路径 `(0,0)` high-water）；`nlos-resource` 30 passed / 0 failed，clippy/fmt 干净 | TaskAuthority 消费接线、endpoint 签名 effect proof、真实掉电仍未实现；owner-side only，不包含 Task 侧桥接 |
| `B-TASK-008C2G-RES-COMMIT` | Task 侧 Resource cost-receipt 消费接线 | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-task-008c2g-resource-cost-commit.md)：owner-derived 完整聚合（TaskWriteSet 封存 Reservation 集合 + `inspect_cost_receipt` per FINALIZED Reservation），schema v39 双表 immutable 全量明细，Task 同事务嵌套行，重启 replay 只信任 Task 行不重读 owner；`nlos-task` 186 passed + workspace 全绿（500/0/2）；[ADR-0005](./adrs/0005-task-write-set-authority-first.md) authority-first 决策补记；第三十六增量补上混合 rung：`finalize_commit_v3_with_semantic_publications_and_resource_authority[_and_authority_lease]` 双 authority 预校验（plan READY + 每 Reservation FINALIZED）后单 Task 终态事务写入双嵌套收据集合，replay 只信任 Task 行（双 owner 空 fixture 零重读），7431372 混合 fail-closed 守卫移除，nlos-task 193 passed + workspace 全绿（507/0/2）；第三十七增量补上桥接 kill-window 故障注入矩阵：11 项测试 × 六窗口（pre-commit IOERR/ENOSPC、PowerLossAfter commit 点、torn WAL tail、replay storm、mixed 双侧同生同灭）× 双 rung，全部 durable prefix 收敛且 replay 逐字节幂等，零生产代码改动、未发现缺陷，nlos-task 204 passed + workspace 全绿（518/0/2） | 跨 authority 契约已定（ADR-0013 verify-then-commit+有界收敛）；真实掉电采分层阶梯策略（层 1 fs 语义矩阵优先）；CI 未接 |
| `B-OP-FENCE-002` | Operation owner endpoint proof/readback + durable prepare→activate | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md)：owner-derived proof/readback、schema v4 immutable preparation/activation receipt、cancel/generation fence 与重启 exact replay；TaskWriteSet 接线见 [B-TASK-008C2G-OP](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md) | 跨 authority/TaskWriteSet activation、跨进程签名/租约/attestation、Channel endpoint、Operation completion 仍未实现 |
| `B-OP-FENCE-003` | Operation dispatch activation proof/readback | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-op-fence-003-dispatch-activation-readback.md)：owner-derived activation proof（generation fence/preparation 一致性/receipt 身份重推导/状态机交叉复核）、`OperationNotActivated` fail-closed、重启 replay 与 cancel 后 durability；`nlos-store` 48 passed / 0 failed / 1 ignored，clippy/fmt 干净；第三十八增量补上 TaskWriteSet 消费接线：`request_effect_permit_with_operation_authority` 在铸造 one-shot EffectPermit 前经 `inspect_activation_proof` 校验（存在 + 精确 generation，validation-only），replay 只信 Task 行不重读 owner（空 authority fixture 验证），legacy authority-free 路径不变，nlos-task 211 passed + workspace 全绿（525/0/2） | 跨 authority activation、Channel linkage、corruption-fault 注入矩阵、真实掉电仍未实现 |
| `B-CHANNEL-001` | Durable Channel endpoint authority | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-channel-001-endpoint-authority.md)：canonical commit `6b7285e` 已推送，Rust cross-platform/MSRV run [32649416604](https://github.com/cty12356541/llmos/actions/runs/32649416604)、Pages [32649416595](https://github.com/cty12356541/llmos/actions/runs/32649416595) 与 Schema fuzz smoke [32649416610](https://github.com/cty12356541/llmos/actions/runs/32649416610) 均成功；owner 派生 ChannelId/generation fence/CAS rotate、authority 派生 TaskParticipantId endpoint proof 与重启 replay；第三十九增量补上 Task 侧接线：`register_channel_participant`（owner proof 回读 → ChannelTopic code 4 注册）+ `ChannelTopicBinding`(code 7) effect endpoint，seal 解析/permit freeze 逐字节复验 owner 三元组，rotate 后 fail-closed；schema v40 表重建扩 CHECK 1..7（v24 模式幂等预检）；root 域 `/v1` 不变，旧 seal replay 逐字节一致，nlos-task 217 passed + workspace 全绿（531/0/2）；第四十增量补上 EffectPermit channel gate：`request_effect_permit_with_channel_authority` mint 前回读当前 generation proof 并逐字节复验 sealed 三元组，rotate 后 fail-closed，replay 只信 Task 行（空 authority fixture 反证），legacy 与 operation 变体不变，nlos-task 223 passed + workspace 全绿（537/0/2）；第四十一增量补上 combined 全-authority 构造器：导出 `Authorities<'a>` 边界结构体（六 Option 字段）+ `seal_task_write_set_with_authorities_struct` / `request_commit_permit_with_authorities_struct` additive 入口（内层零改动、既有梯子保留），混合 Operation+Channel 写集自此可 seal/permit freeze 双重复验/replay 字节相等（梯子不可达性已实证钉住为回归测试），nlos-task 229 passed + workspace 全绿（543/0/2）；第四十二增量三车道 struct 化收尾：`EffectPermitAuthorities` 双 gate 组合入口、`FinalizeSpec` finalize 吸收（钉住并修复两个梯子不可表达缺口）、15 个梯子构造器 `#[deprecated]`（lease 入口豁免），commits `e8a7256`/`ff6ccab`/`88a9770`，workspace 全绿（558/0/2）；第四十三增量 queue delivery 前缀 + 故障矩阵：schema v2（immutable entries + consume/trim 双 high-water + bytes 簿记）、`enqueue`（fence CAS + capacity admission `QueueFull` 零部分状态 + idempotency）/有序 `receive`（跨代全序）/单调 `ack`/显式 `compact`（钳制 consume，trigger 守卫 DELETE）、CorruptRecord 交叉校验、重启 replay（commits `7faae15`）；13 项 kill-window 故障矩阵（PowerLoss 双向/torn WAL 33 点穷举/rotate CAS 无中间代/replay storm，commit `c6c9ffd`）并抓出反例 D-1：`inspect_channel` head fence 交叉校验空转自比，已改为以最新 generation 行为权威对照并转正回归测试（commit `0c9b3f1`）；nlos-channel 27 passed / 0 failed | Topic routing/fanout、payer accounting、commit+wakeup 接线（依赖 B-PROCESS wait registry）、ack 消费身份绑定、跨进程/多机语义、真实掉电仍未实现；其中 Topic routing/fanout 与 payer binding 已由第四十四增量移交 `B-TOPIC-001`（[ADR-0007](./adrs/0007-topic-service-single-log-fanout.md)），Channel 增补 queue delivery 故障矩阵与 D-1 修复后 27 passed / 0 failed |
| `B-TOPIC-001` | Topic 服务层单 log fanout（ADR-0007） | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-topic-001-topic-service-single-log-fanout.md)：新 crate `nlos-topic`（schema v2），TopicId/SubscriptionId authority 派生，create 策略（RSM-FANOUT-001 全参数）fail-closed + replay，subscribe max_recipients admission，publish 恰好一次 enqueue + PENDING_ENQUEUE 崩溃窗口补投收敛（verify-then-commit），poll/advance per-subscriber 单调 CAS 慢消费者隔离，compact 钳制 min-live-cursor，republish cascade 预算 CAS（耗尽/深度越界 fail-closed）+ 父链环检测 + 预算审计不变量；14 项 kill-window 故障矩阵（PENDING_ENQUEUE 跨权威双向收敛、双侧 torn WAL、advance CAS 窗口、compact 钳制），无缺陷钉住；commits `89f966e`/`345a959`/`05ff1ff`，nlos-topic 32 passed / 0 failed，workspace clippy/fmt 全绿 第四十五至四十七增量关闭 ack 消费身份绑定（`3d42dc6`）、弃用 token-free 旧入口（`a356f97`）并执行 delivery attempts 隔离语义（`c74e5f4`，50 passed）；第五十三/五十四增量关闭匹配谓词（`852098a`）、retention 执行（`504a311`/`fa62a00`）、payer 计量 ledger（`fc64a20`，86 passed）；运行时自动 republish、扣费/信用（ledger 为记账承诺）、共享 channel 分摊、跨进程/多机、真实掉电 |
| `B-WAIT-001` | Durable wait registry（ADR-0008，B-PROCESS 家族前缀） | `PARTIAL_PASS` | [Evidence](../evidence/stage-b/b-wait-001-durable-wait-registry.md)：新 crate `nlos-wait`（schema v1），register_wait 经 channel owner 回读绑定 fence 快照 + WaitId 派生 + 漂移冲突，notify_commits 单事务批量 CAS `PENDING→WOKEN` + 回执重放不重复翻转，cancel 按 WaitId fail-closed 状态机，binding_digest trigger 冻结 + 读时重derive，重启 replay；13 项 kill-window 故障矩阵（notify 跨权威窗口双向证明无部分翻转、IOERR/ENOSPC、PowerLoss 双向、torn WAL、replay storm、注入后 trigger 守卫仍有效），零缺陷钉住；commits `401c817`/`04839cc`/`7acded5`，nlos-wait 26 passed / 0 failed，workspace clippy/fmt 全绿 第五十一增量落地 runtime-tokio WakeSink 消费接线（`3b005e6`，commit+wakeup 单机闭环，runtime-tokio 37 passed）；第五十三增量落地 wait 侧 rehydration（`d3cb9a5`，runtime-tokio 45+1）；fiber 执行状态重建（B-PROCESS 检查点域）、binding 语义解释、per-channel notify 水位、跨进程等待本地 IPC 前缀已落地（`f5fed22`，跨 Principal 认证模型已定（ADR-0011）、实现未决）、真实掉电 |
| `B-CONTROL` | CLI/API/NL/GUI 共用 ControlCommand 与 Receipt | `PARTIAL_PASS` | [B-CONTROL-001](../evidence/stage-b/b-control-001-control-command-cli.md)：ControlCommand/Receipt 有界类型面，统一 dispatch 走 SystemControl 既有 handler 路径；CLI bin 真实 Unix socket roundtrip；in-process 与 CLI 两路径 Receipt 逐字节等价有测试钉住；[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md)：受限语法 NL + ExportMetrics + 四命令同义词（commit `e66167e`）+ **InspectProcess NL/CLI**（commit `e40de48`）+ **InspectTask socket parity + InspectResource NL/CLI**（commit `b75d8c5`，§W17-005）+ **六命令 EN/ZH 同义词扩展**（commit `ee7363a`，§W18-005）+ **inspect 同义词 `查看 健康`**（commit `3c12370`，§W19-005）+ **`检查健康`/`检查 健康`**（commit `c4567c2`，§W20-005）+ **`health status`/`健康状态`/`健康 状态`**（commit `76cf285`，§W21-005）；59+ 测试 | GUI 路径未接、控制操作面仍极小、pause/cancel 无 ControlCommand 变体、权限 UI 与多层手动调度、ResourceInspector 生产接线 |
| `B-ARTIFACT` | 内容寻址 Artifact、metadata、reconcile、GC | `IN_PROGRESS` | [B-ARTIFACT-001](../evidence/stage-b/b-artifact-001-content-addressed-store.md)：内容寻址 blob 五步写入协议 + SQLite metadata + 崩溃窗口/reconcile + cache 分域 + Windows 目录 fsync 最小前缀（commit `27b205f`，Windows 实机待 CI 复验）PARTIAL PASS；[B-ARTIFACT-002](../evidence/stage-b/b-artifact-002-staged-publication.md)：staged revision + Artifact 域内原子 publish + immutable publication receipt + v1→v2 迁移（33 测试）；[B-ARTIFACT-004](../evidence/stage-b/b-artifact-004-gc-orphan-collection.md) GC 执行；[B-ARTIFACT-005](../evidence/stage-b/b-artifact-005-retention-policy.md) retention policy；[B-ARTIFACT-006](../evidence/stage-b/b-artifact-006-provenance.md)：per-revision provenance 最小前缀（commit `446730f`）PARTIAL PASS；[B-TASK-007B1](../evidence/stage-b/b-task-007b1-authority-endpoint-proofs.md)：per-head authority endpoint proof PARTIAL PASS | Task registry/operation admission 接线、加密/lineage/backfill/legal hold、sync/对象存储后端、真实 ENOSPC 探针 |
| `B-SLICE-K` | Slice K：Package → Application → Task → Fiber → Operation → Receipt → 控制 | `PARTIAL_PASS` | [B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md)：`crates/nlos-slice-k` 全链贯通 + lifecycle disable/uninstall 演示（09b/09c，commit `fc5d7f1`）+ 竞争场景（`3500c9c`）+ **uninstall 后显式 orphan GC**（commit `daafa75`，§10）+ **background task/process binding inspect 接线**（commit `4849cd3`，§11，10 集成测试）+ **全链 registration inspect 断言**（commit `689d557`，§12，12 集成测试）+ **双 process binding inspect 读回**（commit `10719a3`，§13，W21-002，13 集成测试）+ demo EXIT=0 | 单机单进程演示级；TaskSpec 无自由字段致 application↔task 关联在 slice 层；NL 路径未接；Task/Process teardown 与 rollback/自动 GC 未做 |

## 4. 已验证的当前事实

### 4.1 Runtime

- 两个 Tokio worker 可承载并取消 100K 极简 waiting Fiber；当前证据最大 RSS 约 128.39 MiB。
- 10K 测试默认进入 workspace 测试；100K 作为显式规模探针运行。
- 这只证明当前 Apple Silicon/macOS workload 的局部 ScaleProfile，不证明所有 PC 的 PID 级 Agent 容量。

### 4.2 Operation fence

- `REGISTERED → DISPATCHED → terminal` 与 cancel 分支已实现。
- late callback 不得唤醒旧 Fiber，但会进入 reconciliation。
- duplicate callback 幂等；CallbackId substitution、stale Operation/Fiber generation 会被拒绝。
- cancel/completion 竞态只产生两个合法线性化结果。

### 4.3 Durable authority

- Operation state、Receipt identity 和 `WakeFiber | ReconcileEffect` Outbox 在同一个 SQLite `BEGIN IMMEDIATE` 事务中提交。
- 使用 WAL/FULL、单 writer admission、revision CAS、固定宽度 ID/epoch 编码和 schema version fail-closed。
- 数据库重开、Outbox ACK 重放、异常退出和 durable cancel/completion race 已有测试。
- Outbox 仍是 at-least-once：consumer 必须 generation-aware、幂等，不能把重复投递误判为新 effect。

### 4.4 Outbox → Tokio wake consumer

- pump 在专用 OS 线程驱动（blocking 不进 Tokio worker）；writer commit 后有界 hint + 兜底轮询，writer 路径不被 consumer 阻塞。
- commit 前无 wake；崩溃重放不丢失、不制造旧 generation wake；duplicate 不产生第二次逻辑唤醒/reconciliation。
- runtime 重启后 fiber record 不恢复，重投 wake 分类为 `FiberGone` 并 ACK；durable wait registry/fiber rehydration 属 `B-PROCESS`/Slice K。

### 4.5 Store fault-injection F1–F4

- kill-9 覆盖事务中断、commit 后崩溃和 consumer apply 后/ACK 前崩溃；已提交事务保留，未提交事务不产生 Receipt/Outbox，未 ACK 条目可重投。
- 测试专用 VFS 覆盖硬 I/O error、disk-full 与静默丢写；WAL 半帧截断/后续帧破坏保持合法前缀，未知或不完整尾部不冒充提交。
- 当前 macOS 上只读介质两种 WAL side-file 场景与真实 RAM volume ENOSPC 探针通过；错误向调用者显式传播，解除故障后 authority 可继续。
- checkpoint 模式、长读事务、online backup、WAL triplet 与仅复制主文件的正反恢复语义已有测试；这些仍是单机局部证据，不替代真实掉电和跨平台验证。

### 4.6 Store schema migration F5 与 durable dedup/result

- durable schema 已从 v1 演进到 v3：v2 增加按 Operation/generation/sequence 的 Outbox 恢复索引；v3 增加按 Application/service/method/key 隔离的 dedup/result authority。
- 首次 key claim 与 Operation 注册同事务；terminal Operation、Receipt、稳定 service result 和 Outbox 同事务。相同 key/digest 只返回原 Operation 或原结果，不重新授予 dispatch；不同 digest fail-closed。
- golden v1 中的 Operation、Callback fence、Receipt 与未 ACK Outbox 可无损迁移，升级后继续读写；逐写入点故障只留下完整 v1、v2 或 v3。

### 4.7 Store 100K metadata F6

- 100K terminal Operation + 100K pending Outbox 的约 28.95 MB 数据库可快速重开、分页 pending、执行 durable ACK 并再次恢复。
- 当前 macOS dev profile：打开约 0.34 ms、pending 512 条约 0.56 ms、512 次 ACK 约 26.56 ms、再次打开约 0.30 ms。
- fixture 批量生成不计生产写入吞吐；该证据仅覆盖 100K 既有 metadata 下的恢复与队列热路径。

### 4.8 Store cross-platform F7

- Ubuntu、Windows、macOS GitHub Actions 均通过 workspace 测试与 Clippy；Linux 通过 rustfmt。
- Windows 强制终止、fault VFS、authority、Outbox 和 migration 路径已执行；Unix chmod 在 Linux/macOS 执行，真实 ENOSPC 探针仍为 macOS 专属。

### 4.9 Schema envelope 首切片

- `nlos.sabi.Envelope` v1 由 `.proto` 唯一源在构建期生成 Rust 类型，并登记 schema name、major/minor 和 critical extension support。
- unknown major/critical extension fail-closed；更高 minor/non-critical extension 可接受；frame、request ID、service/method 具有公共边界检查。
- forwarding API 保存原始 wire frame，避免 decode/re-encode 静默丢失当前生成器未知的 protobuf field。
- 首个 checked-in golden vector和 7 项 compatibility 测试通过；vendored `protoc` 与 Rust 生成链路经 Ubuntu/Windows/macOS CI 复验，不等于三语言、CBOR、fuzz 或 typed IPC 完成。

### 4.10 Schema 跨语言生成与 breaking gate

- Buf 以固定版本从同一 `.proto` 生成 TypeScript/Python type bindings；Rust 仍由 Cargo build 生成，三语言读取同一 golden vector。
- TypeScript/Python conformance 覆盖主次版本、critical/non-critical 扩展与 unknown protobuf field；生成物 checked in，并由 CI 重生成后检查 tracked/untracked drift。
- Buf STANDARD lint + FILE breaking policy 已接入；临时删除 `Envelope.method` field 4 的反例被明确拒绝。
- 当前 IDL 尚无 RPC service，因此不能声称已有三语言 service client；type generation/drift/conformance 已在 Ubuntu/Windows/macOS 通过。

### 4.11 Deterministic CBOR 与签名域

- `nlos-canonical` 实现 RFC 8949 core deterministic CBOR 严格子集；schema/major/minor、`sha-256`、object ID、payload digest 和 critical/noncritical opaque extensions 进入 canonical body。
- signing preimage 使用两个 `u32_be` 长度前缀绑定 ASCII domain 与 CBOR body；verifier 必须提供 expected domain，Protobuf bytes 不进入此路径。
- 禁止 duplicate/乱序 key、indefinite、非最短整数、tag、float/NaN、算法替换、额外嵌套与超界输入；decoder re-encode 后逐字节比较。
- CDDL、CBOR body golden、preimage golden 和 13 项正反测试经 Ubuntu/Windows/macOS 通过；实际 SHA-256/signature、完整业务 schema 和跨语言 CBOR 尚未实现。

### 4.12 Protobuf / CBOR sanitizer fuzz smoke

- 独立 `fuzz/` package 提供 Protobuf envelope、canonical body、signing preimage 三个有界 target；生产 workspace 不依赖 libFuzzer。
- checked-in corpus 覆盖 unknown Protobuf field，以及 duplicate/order/non-shortest/indefinite/tag/float/length/major/minor/extensions/domain 篡改。
- CBOR/preimage 任意成功解码都必须重新编码后逐字节等于输入；critical support set 与 expected domain 在 target 内显式校验。
- macOS arm64 AddressSanitizer 本地 33 秒共执行 15,499,860 次，无 crash/timeout/OOM/断言反例；这只是 smoke，不是长期 fuzz 或 production claim。

### 4.13 本地 typed IPC 初始切片

- `LocalRpcService.Exchange` 以独立 request/response wrapper 进入同一 Protobuf IDL；Rust 生成 transport-neutral client trait，TypeScript/Python 生成 service descriptor。
- `nlos-ipc` 实现统一 4-byte length framing、1 MiB 硬上限、connect/read/write timeout、authorization-before-read、单 in-flight backpressure、request ID correlation、原始 response forwarding，以及不确定 exchange 后连接 fail-closed。
- 新增 `PeerCredentialBinding` / `ExactPeerAuthorizer`：服务可把一次观察到的 Unix PID/UID/GID 或 Windows peer identity 逐字段绑定，任何 tuple/platform 漂移在读 frame 前拒绝；这是 OS credential pre-gate，不是 NLOS Principal、签名 attestation 或 authority lease proof。
- macOS 真实 Unix socket 往返、owner-only `0600`、peer credential hook，以及超界、半帧、断连、未授权、串线、并发积压和 exact credential drift 等 9 项 IPC 测试通过。
- Windows named pipe adapter 已实现 local-only/first-instance/有界实例和 buffer、identification QoS、有界 busy retry；Windows-only 往返/timeout 测试和整仓 Clippy 已由 [三平台 run 30730221706](https://github.com/cty12356541/llmos/actions/runs/30730221706) 通过。
- B-SCHEMA-005 当时尚无 TypeScript/Python transport runtime client；该缺口已由 4.14/B-SCHEMA-006 补齐。ServiceDirectory runtime、Capability、deadline/cancel、Operation/Receipt、自动重连、Windows token/ACL、NLOS principal mapping、签名 peer attestation 和 lease/adoption 仍未实现。

### 4.14 TypeScript/Python IPC client 初始切片

- Node `net.Socket` 和 Python asyncio client 已实现与 Rust 相同的 4-byte framing、1 MiB bound、connect/read/write timeout、单 in-flight backpressure、compatibility gate、request ID correlation 和失败后 connection poison。
- 两种 client 均通过真实 macOS Unix socket 调用 feature-gated Rust conformance server；测试同时覆盖 unknown major preflight、并发 backpressure 和 unavailable endpoint。
- [三平台 run 30734744799](https://github.com/cty12356541/llmos/actions/runs/30734744799) 已通过 Rust server ↔ TypeScript/Python client 真实组合；Windows Node named pipe 与 Python Proactor 路径均成功。
- ServiceDirectory/common SABI、双向 peer auth、自动重连与 SDK 发布尚未完成，因此当前只记 `SDK-2 CANDIDATE / PARTIAL`。

### 4.15 ServiceDirectory schema 与协商内核初始切片

- `nlos.sabi.ServiceDirectory` v1.0 已定义 resolve/negotiate、candidate/binding、local transport 和 typed compatibility error，并进入 schema registry；payload 独立限制为 64 KiB。
- resolve candidate 不携带 endpoint address；只有 negotiate 满足 schema major/minor、required feature 和 supported transport 后才返回 binding。
- Rust `SnapshotDirectory` 在注册时拒绝 malformed/duplicate binding，并按更高 minor、更高 generation、更小 binding ID 确定性选择；Rust/TS/Python 已通过同一 resolve request golden。
- [三平台 run 30735589673](https://github.com/cty12356541/llmos/actions/runs/30735589673) 与 [fuzz regression 30735589675](https://github.com/cty12356541/llmos/actions/runs/30735589675) 已成功；当前仍只记协议与 Rust core `PARTIAL PASS`。真实目录 IPC server、TS/Python resolver、watch/describe_error、lease/撤销和 common SABI 仍未完成。

### 4.16 TypeScript/Python 目录两跳链路

- feature-gated Rust fixture 同时提供 directory 与 business endpoint；directory payload 通过现有 bounded IPC 承载，协商结果来自 `SnapshotDirectory`。
- TypeScript/Python SDK 只接收 trusted bootstrap endpoint，校验 directory response/binding 后关闭目录连接，再自动连接返回的 business endpoint。
- [三平台 run 30736741324](https://github.com/cty12356541/llmos/actions/runs/30736741324) 已通过两种语言的 `bootstrap → negotiate → business exchange` 组合，覆盖 Linux/macOS Unix socket 与 Windows named pipe。
- bootstrap 仍是 raw endpoint，业务 schema 暂复用 Envelope；Namespace handle、生产目录、peer auth 和 common SABI 未完成，因此状态保持 `SDK-2 CANDIDATE / PARTIAL`。

### 4.17 common SABI 元数据与安全重试

- Envelope additive minor=1 candidate 已区分 exchange request ID、correlation ID 与 IdempotencyKey，并承载 caller/task fence、deadline、Capability/Reservation、proposal digest、Operation/Receipt reference 和 typed common failure。
- Rust/TypeScript/Python validators 按 method semantics 要求 mutation idempotency 与 long-running deadline；`E_UNCERTAIN`/`E_EFFECT_UNKNOWN` 只能指示查询 Operation 或使用原 key 重试，`E_PARTIAL` 必须关联 Receipt。
- 已修正终止失败语义：side-effecting response 只有在没有 `failure` 时才要求 Operation/Receipt；已知 `SabiFailure` 可明确表示“未接受副作用”，而 `E_UNCERTAIN`/`E_EFFECT_UNKNOWN`/`E_PARTIAL` 仍分别强制 Operation、原 key retry 或 Receipt。Rust/TypeScript/Python conformance 均覆盖该反例。
- 两个跨语言 golden 和 fail-closed 反例已在本地通过；目录两跳 fixture 的业务请求也真实携带 common metadata，由 Rust 服务入口校验后返回 Operation/Receipt，再由 TS/Python 校验。
- [三平台 run 30737782776](https://github.com/cty12356541/llmos/actions/runs/30737782776) 与 [fuzz run 30737782772](https://github.com/cty12356541/llmos/actions/runs/30737782772) 已成功，覆盖 Linux/macOS Unix socket 与 Windows named pipe。
- 本切片当时尚无 durable dedup/result；该缺口的三平台 authority 已由 4.18/B-SCHEMA-010 补齐，真实 IPC 与 server restart 三平台组合由 4.19/B-SCHEMA-011 补齐，初始 deadline/cancel durable 路由由 4.20/B-SCHEMA-012 推进，OperationControl/timer 初始切片由 4.21/B-SCHEMA-013 补齐。正式 SDK facade、Receipt authority、Capability authorization 和完整 server fault matrix 仍未完成，因此仍是 `SDK-2 CANDIDATE / PARTIAL`。

### 4.18 durable same-key dedup/result authority

- SQLite v3 已持久绑定 `(ApplicationId, service, method, IdempotencyKey)`、canonical request digest、Operation、Receipt 与有界稳定 service result。
- 首次 claim 才返回 `Created`；重连/重开后的相同 key/digest 返回 `PendingOrUncertain` 或逐字节原结果；不同 digest 和结果篡改被拒绝。
- crash-window、exact replay、冲突、immutable result、migration 和 online backup 已由本地与[三平台 run 30738888761](https://github.com/cty12356541/llmos/actions/runs/30738888761) 验证；详见 [B-SCHEMA-010](../evidence/stage-b/b-schema-010-durable-idempotency-result.md)。
- 真实 SABI server 接线与 server restart 组合已由 4.19/B-SCHEMA-011 补齐并通过三平台，deadline/cancel/uncertain 初始状态机由 4.20/B-SCHEMA-012 推进并通过三平台，独立 OperationControl 与 async timer worker 由 4.21/B-SCHEMA-013 推进。正式 SDK facade、完整 fault matrix、Receipt body 和 retention/GC 仍未完成，因此不升级 SDK 等级。

### 4.19 durable idempotency 真实 SABI 重连

- Rust directory-chain business handler 已接入 SQLite authority，并由可信 adapter 实际计算 payload SHA-256。
- fixture 在 durable commit 后、response write 前主动断线；TS/Python poison 原连接，以原 key 和新 exchange ID/correlation 重连，回放原 Operation/Receipt/result，server 断言 mutation dispatch 精确一次。
- 同 key/不同 payload 返回 `E_CONFLICT + DO_NOT_RETRY`；保持 `DISPATCHED` 的新 Operation 返回 `E_UNCERTAIN + QUERY_OPERATION_OR_RETRY_SAME_IDEMPOTENCY_KEY`。
- 接线明确了 durable `result_wire` 与每次重建的 transport envelope 必须分层；同进程重连已由本地与[三平台 run 30740180511](https://github.com/cty12356541/llmos/actions/runs/30740180511) 验证。新增组合把 commit/recovery 拆为两个独立 Rust 进程，恢复进程重绑目录和业务 endpoint、重开同一 SQLite authority，TS/Python 重新协商后回放原结果且恢复进程零次新 dispatch；[三平台 run 30741046472](https://github.com/cty12356541/llmos/actions/runs/30741046472) 已成功。详见 [B-SCHEMA-011](../evidence/stage-b/b-schema-011-durable-idempotency-ipc.md)。

### 4.20 deadline/cancel durable 服务端状态机

- `cancel_idempotent_before_dispatch` 原子提交 `CancelledBeforeEffect + Receipt + stable result + WakeFiber`，已 dispatch 的 Operation 无法被该路径改写为 no-effect；重开、精确回放和冲突已有测试。
- Rust SABI handler 用同宿主确定性 monotonic 检查点覆盖 dispatch 前 deadline/cancel，以及 dispatch 后 cancel/deadline；后两者先推进 cancel epoch，再把迟到 callback durable 分类为 `PartialEffect`/`EffectUnknown` 和 `ReconcileEffect`。
- TS/Python 真实 IPC 校验 `E_DEADLINE`、`E_CANCELLED`、`E_PARTIAL`、`E_EFFECT_UNKNOWN` 及其 Operation/Receipt/retry 组合；[三平台 run 30741733804](https://github.com/cty12356541/llmos/actions/runs/30741733804) 已成功。详见 [B-SCHEMA-012](../evidence/stage-b/b-schema-012-deadline-cancel-state-machine.md)。

### 4.21 OperationControl 与异步 deadline worker

- 新增 `nlos.sabi.OperationControl` v1.0 的 Query/Cancel/Status payload、Rust/TypeScript/Python 生成物、registry 与独立 64 KiB bound；八种 durable lifecycle 状态保持可区分。
- `request_cancel_idempotent` 以 Operation generation 和 `expected_cancel_epoch` 做 SQLite 事务 CAS：首次取消只推进一次，精确重试不重复推进/发 Outbox，completion 先提交时只返回既有终态。
- TS/Python 真实 IPC 已验证 `DISPATCHED(0) → CANCEL_REQUESTED(1)`、cancel replay 与 query；独立 Tokio timer task 又验证 `REGISTERED(0) → CANCELLED_BEFORE_EFFECT(1)`，worker 精确一次成功、零失败。[三平台 run 30743421174](https://github.com/cty12356541/llmos/actions/runs/30743421174) 与 [fuzz run 30743421200](https://github.com/cty12356541/llmos/actions/runs/30743421200) 已成功，保持 `PARTIAL PASS`。详见 [B-SCHEMA-013](../evidence/stage-b/b-schema-013-operation-control-timer-worker.md)。

### 4.22 durable TaskAuthority 与双 Attempt 唯一 CommitPermit（B-TASK-001）

- `nlos-task` crate（schema v1，WAL/FULL 回读 fail-closed、单写者 `BEGIN IMMEDIATE`、未知 `user_version` 拒绝）实现 Task 注册、冻结输入 digest 包快照绑定、TaskHead revision CAS；初始 head 为 `commit_seq=0` + domain-separated 空 effect-history root。
- 双 TaskAttempt 独立 generation/取消域绑定同一 snapshot；snapshot 行 immutable trigger，同 ID 异 bytes fail-closed `SnapshotConflict`。
- CommitPermit 线性化 CAS：无 outstanding permit 才签发；snapshot 绑定与当前 head 逐位不等 → `CONFLICTED`；他人持有 → `SUPERSEDED`（带 winner 身份）；同 key 同 bytes 重放原 permit，异 bytes fail-closed；磁盘部分唯一索引使第二个 outstanding permit 不可表示；CLOSED 后可再竞争。
- cancel-first 线性化：cancel_epoch 恰好递增一次后新 permit 拒发并写 closure receipt（head 不变）；permit-first：permit 不被 cancel 清除，holder 可 finalize 推进 head；effect 级 fencing 推迟到 EffectPermit 切片。
- 重启恢复完整、重放一致、幽灵 permit 不可表示（permit/receipt ID 确定性派生）；14 项测试与 workspace clippy/fmt 本地通过，三平台 CI 已通过（[run 30905979180](https://github.com/cty12356541/llmos/actions/runs/30905979180)），详见 [B-TASK-001](../evidence/stage-b/b-task-001-task-authority-commit-permit.md)。
- 证据等级为单节点局部 H3 + 三平台复验、PARTIAL PASS：EffectPermit/effect history/PermitAdoption/惰性物化/Process 绑定未实现，digest 为占位公式，未接 fault-injection。

### 4.23 EffectPermit 签发与逐槽 EffectSlot 状态机（B-TASK-002）

- `nlos-task` schema v1→v2 纯增量迁移（`effect_slots`/`effect_permits`/`effect_receipts`/`permit_effect_sets` 四表），golden-v1 无损迁移与失败回滚测试通过。
- `LogicalEffectId`/`idempotency_identity_digest` 按固定 domain-separated 公式派生；descriptor 按构造排除 AttemptId/ActionId/OperationId/incarnation/nonce（TASK-EFFECT-ID-001 禁止项不可表示）；跨 attempt 同一 descriptor 同一身份。
- 只有 CommitPermit 持有者可签发 EffectPermit（TASK-RACE-001）：loser/陈旧 generation/错误 epoch/未声明 slot 全类型化拒绝；签发 CAS PLANNED→PERMITTED + 一次性 dispatch token；双线程竞态恰好一胜一拒（DispatchTokenConsumed）。
- cancel 线性化：cancel 后迟到 dispatch 类型化 `CancellationCommitted` 且 slot 保持 PERMITTED；未消费 token 收口 NO_EFFECT；已消费 token 不得伪装未执行、cancel 后仍可登记真实结局。
- finalize 收紧：任何 PLANNED/PERMITTED/DISPATCHED/EFFECT_UNKNOWN slot 禁止关闭 permit；EFFECT_UNKNOWN 跨重启持久阻塞；无声明 effect 的旧流程行为不变（14 项旧测试回归）。
- 13 项新测试 + workspace clippy/fmt 通过，详见 [B-TASK-002](../evidence/stage-b/b-task-002-effect-permit-dispatch.md)；证据等级单节点 H3 候选：TASK-EFFECT-003 quarantine/reconcile、跨 Attempt effect history、required 成功语义、三点崩溃注入均未实现。

### 4.24 TaskAuthority fault-injection（B-TASK-001 增量）

- `nlos-store-fault` VFS 对齐 PoC-0003 F1–F4 矩阵移植至 B-TASK-001 表组，6 行全 PASS：kill-9 中断事务完全回滚无痕迹；commit 后崩溃全部已提交事实（head/receipt/closure/cancel_epoch）逐位保留且重放一致；硬 I/O 错误与 ENOSPC 显式 typed 传播无半截状态；静默丢写幻影 permit 重开不可见、WAL 撕裂尾部整体隐藏且合法前缀保留、重做确定派生同 ID 真实持久；故障解除后从已提交前缀完整继续（head=2 双 attempt 收口）。
- `PRAGMA integrity_check` 独立复核每行通过；`nlos-task` 零 `src/` 改动（`open_with_vfs` 与 `nlos-store` 同构）。
- 详见 [B-TASK-001 fault-injection](../evidence/stage-b/b-task-001-fault-injection.md)；限制：macOS VFS 模拟 ≠ 真实断电、三平台 CI 已随 workspace run 32099012698 覆盖本文件、effect 表组（B-TASK-002 新增）与 F4/F5（checkpoint/backup/migration）矩阵未覆盖。

### 4.25 EFFECT_UNKNOWN quarantine/reconcile、跨 Attempt history 与 required 语义（B-TASK-003）

- schema v2→v3 纯增量迁移（`effect_history`/`task_quarantine_receipts`/`task_adoption_receipts`/`task_reconcile_receipts`/`task_effect_sequences`/`task_finalize_proofs` 六表），golden-v2 无损迁移与失败回滚测试通过。
- EFFECT_UNKNOWN 全生命周期：finalize/close 遇 unknown → permit 不可复用 `QUARANTINED` tombstone（TaskHead 冻结、禁发新 winner、attempt SUPERSEDED）；`adopt_permit` 限权 `RECONCILE_CLOSE_OR_QUARANTINE_ONLY`（禁新 EffectPermit/dispatch，`AdoptionScopeViolation`）；`reconcile_effect` 单事务 `UNKNOWN → RECONCILING → EFFECT_CLOSED | CONFIRMED_NO_EFFECT | 回 QUARANTINED`，重放逐字节一致、异 proof `HistoryConflict` 无双重 reconcile。
- 跨 Attempt effect history：`EFFECT_CLOSED`/`CONFIRMED_NO_EFFECT` 与 slot 闭合同事务追加（seq 无洞、root 重算、空 root 与 B-TASK-001 初始 head 逐位兼容）；required 未满足且已有 effect → `PARTIAL_EFFECT`（有 required 满足）/`FAILED_AFTER_EFFECT`（零满足），fence 严格 +1、head/root/fence 同 CAS，stale-fence snapshot `CONFLICTED`；`lookup_effect_history` 跨 attempt 回读；已闭合 LogicalEffectId 再 dispatch 被拒 `EffectAlreadyClosed`。
- required 成功语义完整化：`COMMITTED` 要求 required 槽 `EFFECT_CLOSED`+断言 或 `NO_EFFECT`+CNA+snapshot 绑定证明；普通 NO_EFFECT 与 `CONFIRMED_NO_EFFECT` 永不满足 required；skip 绝不写成 COMMITTED；legacy `finalize_commit` 通道冻结 B-TASK-002 语义（兼容层，见 B-TASK-003 §3.5）。
- 21 项新测试 + 仅 1 处旧测试适配（golden v1 版本戳 2→3），详见 [B-TASK-003](../evidence/stage-b/b-task-003-reconcile-effect-history.md)；证据等级单节点 H3：跨 term adoption、真实 gateway proof、compensation 执行、TaskGroup 均未实现。

### 4.26 三点崩溃窗口与 effect 表组故障矩阵（B-TASK-003 增量）

- 三窗口 kill-9 注入全 PASS：窗口1（token 未消费）重启后 PERMITTED 可证明、NO_EFFECT 收口合法、登记 outcome/伪造 token 类型化拒绝；窗口2（DISPATCHED 未闭合）不冒充成败、finalize 阻塞、拒绝 NO_EFFECT 改名、EFFECT_UNKNOWN 跨二次重开持久阻塞且 permit 保持 ISSUED 不冒充失败；窗口3（Receipt 前）登记 EFFECT_CLOSED 后 required 槽 COMMITTED。
- effect 表组 F1–F4 对齐矩阵 6 行全 PASS：kill-9 中断无半截 slot；commit 后崩溃 slot/permit/token/receipt/summary 逐位保留且重放一致（迟到登记 PermitNotIssued）；IoErr/ENOSPC typed 传播无假成功；静默丢写幻影 EffectPermit 不可见、WAL 撕裂尾部隐藏幻影 DISPATCHED；故障解除后从已提交前缀继续至 head=2。
- 四态区分断言：`blocks_finalization` 映射（DISPATCHED/EFFECT_UNKNOWN 阻塞、NO_EFFECT/EFFECT_CLOSED 放行）经公开 API 直接断言；PARTIAL 如实映射为 v2 观测形态（DISPATCHED 未闭合），提交语义归 B-TASK-003 主线。
- 详见 [B-TASK-003 crash windows](../evidence/stage-b/b-task-003-crash-windows.md)；限制：kill-9 ≠ 真实断电、macOS 本地、未对 v3 reconcile/history 表组注入、F4 全集未覆盖。

### 4.27 TaskGroup 组织层（B-TASK-004）

- schema v3→v4 纯增量五表迁移（golden-v3 无损 + 失败回滚测试）：`register_group` 无环父子树（父先存在使环构造上不可产生 + 祖先链防御检查）、每 task 单 root、max_depth 沿祖先链与 max_children fail-closed、QUORUM/REDUCE/BEST_EFFORT 保留拒绝。
- membership content-addressed root + 单调 generation CAS；Admission/Removal Receipt immutable、确定性派生 ID、重放安全；OPEN-only admission（SEALED 冻结）。
- `register_attempt_in_group` 纯增量 API：期望 membership generation/root/policy 逐位校验，漂移 fail-closed（`StaleMembershipGeneration`/`MembershipConflict`）；未绑组 attempt 行为逐位不变（v1–v3 API 零变化，旧测试仅 2 处版本戳适配）。
- 树状取消单事务结构化传播：parent cancel_epoch 恰递增一次 → 全部非终态后代（child group + pre-permit member attempt closure receipt、head 不变）；permit 持有 attempt 不动（permit-first 线性化）；终态/未绑组不动。
- 聚合状态为显式 refresh 派生视图（child 状态是真相权威）：ALL 全成功才 COMPLETED、ANY 任一成功；failure_mode 占位语义 FAIL_FAST（同事务传播取消剩余）/COLLECT_ALL/ISOLATE；quarantine 子树证据使父组降级 PARTIAL 不得 COMPLETED、携带者拒绝移除（`GroupQuarantinedChild`）。
- 详见 [B-TASK-004](../evidence/stage-b/b-task-004-task-group.md)；证据等级单节点 H3 候选：QUORUM/REDUCE、AGENT_INSTANCE、DETACH、LOST/quiescence、WriteSet/Permit/Receipt 组绑定均未实现。

### 4.28 内容寻址 Artifact 存储（B-ARTIFACT-001）

- 新 crate `nlos-artifact`：`ArtifactId + revision + ContentDigest → SQLite metadata`（WAL/FULL 回读 fail-closed、未知 user_version 拒绝），`ContentDigest → 本地内容寻址字节`；目录布局 artifacts/blobs/tmp 与 cache 分域。
- 安全关键写入协议：tmp → fsync → **重读按 SHA-256 校验** → atomic rename → 父目录 fsync → metadata 同事务提交（**blob 持久化永远先于引用事务**）；跨设备 rename typed fail-closed。
- immutable revision（DDL trigger 禁 UPDATE/DELETE）+ mutable head CAS（竞争恰好一胜、`HeadConflict` typed）；读后 digest 重验（撕裂 blob `DigestMismatch` 绝不静默返回错字节）。
- `recover()` reconcile：committed revision 缺 blob typed 列出、孤儿 tmp 清理、孤儿 blob 仅列出供 GC（本切片不删除）；cache 行 blob 缺失降级 miss 自愈；eviction 无任何触及 artifacts/ 的代码路径（同字节双域测试验证）。
- 崩溃窗口全覆盖：rename 前（tmp 孤儿清理）/ rename 后 commit 前（无幻影 revision、孤儿列出）/ commit 后（完全可用）；kill-9 中断完全回滚；ENOSPC/静默丢写 typed 无假成功。
- 26 测试全绿，详见 [B-ARTIFACT-001](../evidence/stage-b/b-artifact-001-content-addressed-store.md)；限制：仅 LOCAL_SINGLE_NODE、无 GC/retention 执行、无加密/Package 验证、recover 只核 presence、Windows 目录 fsync 无 std 等价物（NTFS 日志依赖）、真实 ENOSPC 未测。

### 4.29 v3 表组故障注入（B-TASK-003 增量）

- quarantine/adoption/reconcile/effect-history/finalize-proofs 六表的 F1–F4 对齐矩阵 7 行全 PASS：kill-9 中断 v3 事务完全回滚（幻影 tombstone/history/sequence 不可见，重做确定性派生 ID 一致）；commit 后崩溃 tombstone/adoption/reconcile/history/finalize-proof 逐位保留（异 proof HistoryConflict、重放不双重追加）；PARTIAL_EFFECT finalize 重放 fence 不再 +1、history seq 无洞不双增；IoErr/ENOSPC typed 无假成功；静默丢写幻影 reconcile/adoption 不可见、WAL 撕裂尾部隐藏合法前缀保留；故障解除后 reconcile 重试闭合 + 新竞争完整收口至 head=2。
- v3 语义断言在 v4（TaskGroup）落地后全部保持绿色，无 counter-evidence。
- 详见 [B-TASK-003 fault](../evidence/stage-b/b-task-003-fault-injection.md)；限制：kill-9 ≠ 真实断电、macOS VFS、F4 全集未覆盖、TaskGroup 表组未注入。

### 4.30 WriteSet / CommitPermit / TaskCommitReceipt 组绑定（B-TASK-005）

- `nlos-task` schema v4→v5 纯增量迁移：CommitPermit 与 task receipt 新增可空 `group_id + membership_generation + membership_root + group_policy_digest`；旧 v1–v4 行显式解释为 ungrouped，不推断 membership。
- grouped Attempt 竞争 permit 时从当前 TaskGroup 权威行捕获 binding，并与 `write_set_root` 同事务持久化；新 EffectPermit、dispatch 和 terminal receipt 前逐位复验，membership/policy 漂移 typed `MembershipConflict`，不消费 token、不推进 TaskHead、不关闭 permit。
- TaskCommitReceipt-shaped record 原样复制 permit binding，permit/receipt 跨重启回读一致；结构等价 v4 的旧 ungrouped permit 升级后仍可完成提交且 binding 保持 `None`。
- `nlos-task` 90 项 integration tests、workspace rustfmt 与 crate Clippy 通过，详见 [B-TASK-005](../evidence/stage-b/b-task-005-commit-group-binding.md)；限制：完整 TaskWriteSet、sealed membership rebase、旧 root aggregate 过滤、Artifact/Semantic publication receipts、fault-injection 与三平台 CI 尚未完成。

### 4.31 Artifact staged publication（B-ARTIFACT-002）

- `nlos-artifact` schema v1→v2 纯增量迁移，新增 durable staged revision 与 immutable publication receipt；stage 先持久化 blob 但不插 revision、不推进 canonical head。
- staged record 绑定 task/permit/write-set root，完全重放返回原记录，key 重绑 fail-closed；publish 前逐位复验 binding、blob 与 expected head。
- publish 在 ArtifactAuthority 单个 `BEGIN IMMEDIATE` 内完成 immutable revision + head CAS + receipt + staged state transition；同 head 多候选恰好一胜，败者保持 staged；跨重启 publish/replay 保持同一 receipt。
- `recover()` 将 staged digest 视为权威引用，缺失 staged blob 进入独立报告并阻止发布；`nlos-artifact` 33 项测试通过，详见 [B-ARTIFACT-002](../evidence/stage-b/b-artifact-002-staged-publication.md)。限制：TaskAuthority 跨库 prepare/finalize、nested Receipt、跨 authority 崩溃收敛、v2 VFS 故障矩阵和三平台 CI 尚未完成。

### 4.32 Artifact publication plan（B-TASK-006A）

- `nlos-task` schema v5→v6 纯增量迁移；新增 immutable Artifact commit plan/expectation 表，旧 Task/Attempt/Permit/Receipt 逐位保留。
- canonical expectation set 以固定 domain + 稳定排序计算 root，拒绝空集合、revision=0、重复 staging identity 与重复 Artifact revision；root 必须逐位等于 issued permit 的 artifact-only `write_set_root`。
- planning 复验 holder/generation、TaskHead/history/fence 与 group binding，但只产生 `PLANNED`：不授权 Artifact publish、不关闭 permit、不推进 TaskHead；跨重启 exact replay/inspect 与 DDL 不可变已验证。
- `nlos-task` 96 项 integration tests 通过，详见 [B-TASK-006A](../evidence/stage-b/b-task-006-artifact-commit-plan.md)。限制：READY 晋级、publication receipt 消费、membership freeze、nested TaskCommitReceipt 与跨库收敛仍是当前门槛。

### 4.33 Artifact publication progress（B-TASK-006B）

- `nlos-task` schema v6→v7 新增 immutable nested Artifact publication receipt；task/permit/write-set/staging/artifact/revision/digest/size/head transition 与 plan 逐项强绑定。
- receipt batch 单事务消费：任一冲突全批回滚；1..N-1 项显式 `PUBLISHING`，N/N 项 `READY`，exact replay 不重写时间戳；重启后 partial 集可查询并继续补齐。
- `PUBLISHING/READY` 均保持 permit `ISSUED`、TaskHead 不变，不冒充 finalized；100 项 `nlos-task` integration tests 通过，详见 [B-TASK-006B](../evidence/stage-b/b-task-006b-artifact-publication-progress.md)。限制：publication authorization、prepared finalize、TaskCommitReceipt nested link、自动跨库收敛仍未完成。

### 4.34 Artifact publication authorization（B-TASK-006C）

- `authorize_artifact_publication` 在发布前单事务复验 holder/generation、permit state/write-set、TaskHead/history/fence、group binding，并只允许无 Effect slot 的 artifact-only permit；成功 CAS `PLANNED → PUBLISHING`，零 receipt 状态也可跨重启查询和精确重放。
- 未授权 plan 不再接受 nested receipt；授权后的 grouped plan 在 `PUBLISHING/READY` 期间冻结 Admission/Removal，避免 Artifact canonical publication 后因 membership 漂移阻断 Task finalize。
- permit 仍为 `ISSUED`、TaskHead 仍未推进；103 项 `nlos-task` integration tests 通过，详见 [B-TASK-006C](../evidence/stage-b/b-task-006c-artifact-publication-authorization.md)。限制：prepared finalize、TaskCommitReceipt nested link、ArtifactAuthority 在线验签与自动跨库收敛仍未完成。

### 4.35 Artifact prepared finalize（B-TASK-006D）

- 只有完整 `READY` plan 可进入 `finalize_artifact_commit`；Task receipt、permit closure、Attempt terminal state、TaskHead/control epoch、plan `FINALIZED + task_receipt_id` 在同一个 TaskAuthority transaction 提交。
- `ArtifactTaskCommitReceipt` 返回 Task receipt 与 canonical nested Artifact receipts；重启 exact replay 不重写时间戳、不重复推进 head。terminal CAS 注入失败已验证所有 terminal fact 一起回滚，解除故障后可重试收敛。
- finalize 后 grouped membership freeze 自动解除；105 项 `nlos-task` integration tests 通过，详见 [B-TASK-006D](../evidence/stage-b/b-task-006d-artifact-prepared-finalize.md)。限制：跨 authority coordinator/outbox、自动重启收敛、在线 authorization 验证与新路径完整 VFS/三平台矩阵仍未完成。

### 4.36 Cross-authority commit coordinator（B-TASK-006E）

- 新增无独立持久状态的 `nlos-commit-coordinator` 薄适配层，以一步一个 durable boundary 驱动 `PLANNED → PUBLISHING → READY → FINALIZED`；Task/Artifact crate 保持互不反向依赖。
- TaskAuthority 提供 bounded incomplete-plan scan；coordinator 可在启动后收敛 pending plan。真实双 authority 测试覆盖 authorize 后重启、Artifact publish 后/Task record 前重启、partial/ready 重启、finalize 与 finalized replay。
- `staging_id_for` 公开既有确定性公式，允许 permit/write-set 在 stage 前绑定未来 staging identity。详见 [B-TASK-006E](../evidence/stage-b/b-task-006e-cross-authority-coordinator.md)。限制：完整 VFS fault matrix、Process supervisor 托管、在线 authorization token/签名、冲突处置与混合 Effect write set 尚未完成。

### 4.37 Coordinator write fault matrix（B-TASK-006F）

- 精确注入 Artifact publication receipt、Task nested receipt、Task terminal CAS 三类 SQLite abort；分别验证 no-publication、published-but-unrecorded、READY-but-unfinalized 的真实 durable 状态，均未返回伪成功。
- 每类故障解除后都从原 durable prefix 收敛至同一完整 Task/Artifact receipt；typed `CoordinatorError::Artifact/Task` 保留错误来源。详见 [B-TASK-006F](../evidence/stage-b/b-task-006f-coordinator-fault-matrix.md)。
- 限制：真实 kill-9/ENOSPC/I/O/torn-write 组合矩阵、supervisor 托管、online authorization token/签名和 conflict/compensation 运维路径尚未完成。

### 4.38 Pending scan isolation（B-TASK-006G）

- 新增 `converge_pending_best_effort` 与 `PendingConvergenceReport`：scan 查询失败才整体失败；单 plan authority failure 绑定 plan ID 与 typed source 后继续处理同批其他 plan。
- 条件故障测试验证两个 pending plan 中一个停在 `READY` 时，另一个仍能 `FINALIZED`；故障修复后下一轮只扫描并完成剩余 plan。详见 [B-TASK-006G](../evidence/stage-b/b-task-006g-pending-scan-isolation.md)。
- [ADR-0004](./adrs/0004-task-authority-commit-recovery-owner.md) 已接受 TaskAuthority-owned worker；周期调度、退避和 lifecycle health 已由 B-TASK-006H 推进，jitter、持久升级策略、metrics/运维 API 仍待实现与验证。

### 4.39 TaskAuthority-owned recovery worker（B-TASK-006H）

- `TaskAuthorityCommitRecoveryWorker` 在专用线程启动即执行 bounded pending scan，成功后周期轮询；失败 cycle 使用封顶指数退避，单 plan typed failure 不抹掉同 cycle 已完成计划的统计。
- health 区分 `Starting / Running / BackingOff / Faulted / Stopped`，并报告 cycle、inspect/finalize、连续失败、retry delay 和 plan/authority failure；显式停止可中断长 poll 并 join。
- 三项新增生命周期测试覆盖立即启动恢复、故障退避后修复、阈值 faulted 且 durable plan 不丢失；coordinator integration tests 共 6 项，详见 [B-TASK-006H](../evidence/stage-b/b-task-006h-task-authority-recovery-worker.md)。持久 retry/escalation ledger 与 jitter 已由 B-TASK-006I 建立，worker 接线、运维 API、真实进程/VFS 故障与三平台 CI 尚未完成。

### 4.40 Durable recovery ledger（B-TASK-006I）

- TaskAuthority schema v8 新增 per-plan `RETRYING / ESCALATED / RESOLVED` ledger；failure total CAS、连续/总失败、authority source、next due 与升级/解决时间跨重启保持。
- due scan 排除未到期和 escalated plan；指数 delay 加 plan/ordinal 确定性 ±20% jitter。显式 resume 以 total failures CAS，terminal Task transaction 同时把 ledger 置 `RESOLVED`。
- v5/v6/v7→v8 migration 与 recovery 生命周期测试通过；`nlos-task` 107 项 integration tests 全通过，详见 [B-TASK-006I](../evidence/stage-b/b-task-006i-durable-recovery-ledger.md)。worker 接线与本地 operations health 已由 B-TASK-006J 完成；统一外部接口与真实故障矩阵仍待完成。

### 4.41 Worker durable scheduling/health（B-TASK-006J）

- worker 改用 TaskAuthority due scan，并把 plan failure 以 total-failure CAS 写入 schema v8；等待采用 durable deterministic-jitter due。
- 单 plan 达阈值后持久 `ESCALATED` 并退出自动 scan，worker 继续服务健康 plan；只有控制环基础设施连续失败才 fault worker。
- health 汇总 durable retrying/escalated/resolved；6 项 coordinator integration tests 通过，详见 [B-TASK-006J](../evidence/stage-b/b-task-006j-worker-durable-scheduling-health.md)。限制：统一 IPC/metrics/告警面、错误脱敏与真实故障矩阵尚未完成。

### 4.42 Durable recovery alert acknowledgement（B-TASK-006K）

- TaskAuthority schema v9 新增 immutable acknowledgement Receipt，绑定 exact plan/failure escalation、Principal、IdempotencyKey 和确认时间；failure-count CAS 阻止 stale UI 确认新告警。
- acknowledgement 不隐式 resume/retry/finalize；exact retry 跨重启返回原 Receipt，冲突 key fail-closed。bounded alert list 与 `unacknowledged_escalated` gauge 不暴露本地错误字符串。
- migration、重启 replay、CAS/idempotency、DDL immutability 和不触发 resume 均有 integration test，详见 [B-TASK-006K](../evidence/stage-b/b-task-006k-durable-recovery-alert-acknowledgement.md)。限制：SystemControl protobuf/ServiceDirectory/真实 IPC、Capability enforcement、metrics exporter 与真实故障矩阵尚未完成。

### 4.43 SystemControl recovery contract（B-SCHEMA-014）

- 新增 registry-backed `nlos.sabi.SystemControl` v1；`get` 返回有界 metrics/typed failure/alert snapshot，`submit` 接收统一 ControlCommand acknowledgement，并以 Receipt-shaped result 返回。
- schema 不包含 worker 本地 diagnostic string；Rust validator 对 identity、枚举、CAS、数量、时间、reason 和 Receipt fail-closed，同源 TypeScript/Python bindings 已生成。
- schema tests、Buf lint/format 与 TypeScript typecheck 通过，详见 [B-SCHEMA-014](../evidence/stage-b/b-schema-014-system-control-recovery-contract.md)。本条只记录 schema/validator 证据；TaskAuthority handler、common context/Capability enforcement、ServiceDirectory binding 和 local IPC 的后续实现见 [B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md)。
- 2026-08-23 增加 `ArtifactRecoveryOperationsSnapshot` deterministic golden：Python `SerializeToString(deterministic=True)` 与 TypeScript `toBinary` 和固定 protobuf bytes 逐字节一致，覆盖 optional retry/ack、lifecycle enum、failure authority/id 与 alerts 截断；该项仍只证明 schema encoding/conformance。

### 4.44 SystemControl recovery handler（B-TASK-006L）

- 新增 transport-neutral handler：`get` 合并 worker lifecycle 与即时 TaskAuthority durable gauge/alerts；raw diagnostic string 不跨边界。
- `submit` 强制 caller=issuer、ControlCommandId=IdempotencyKey，并在 pluggable Capability policy 放行后调用 TaskAuthority acknowledgement CAS；payload/common context 返回同一 Receipt，确认不触发 resume。
- 原始 handler 错误新增 bounded `SabiFailure` 分类与 `failure_envelope`：保留 request/correlation identity，清空 payload、Operation 和 Receipt，不把 SQLite/authority 本地诊断带出边界；映射/重试安全测试覆盖 11 项 crate tests。
- `handle_for_ipc` 统一把 `Result<Envelope, SystemControlError>` 转为可被 common validator 接受的 typed response；真实 Unix IPC 拒绝路径验证 `RIGHTS + DO_NOT_RETRY`、空 payload、无 Operation/Receipt 且不产生 acknowledgement。
- 新增真实 Windows named-pipe `RecoverySystemControl` 成功提交与第二连接 durable Receipt replay 测试；三平台 + MSRV Rust CI [32588868965](https://github.com/cty12356541/llmos/actions/runs/32588868965)（含 Windows workspace/clippy/fmt）和 Pages [32588868943](https://github.com/cty12356541/llmos/actions/runs/32588868943) 均成功。
- `recovery_control` 7 项与 `system_control_failure_mapping` 5 项 integration tests 覆盖拒绝路径、framed mutation/replay、ServiceDirectory negotiate、真实 Unix endpoint typed get 和 bounded failure mapping，详见 [B-TASK-006L](../evidence/stage-b/b-task-006l-system-control-recovery-handler.md)。限制：`handle_for_ipc` 尚未迁移到全部生产 IPC caller，真实 Capability/peer authority、Principal attestation、trusted-clock anti-replay、外部 metrics exporter 与多入口 parity 尚未完成。

### 4.45 Recovery metrics export（B-TASK-006M）

- 新增 backend-neutral typed metrics sink 与稳定 catalog；counter/gauge/worker state 不借助 diagnostic string 或 per-plan identity 表达。
- export 每次以 live TaskAuthority summary 覆盖 worker cache 的 durable gauge；故意注入 stale cache 的测试验证 escalated/unacknowledged 均返回权威值。
- metrics 专属 `metrics_export_contract` 现为 3 项测试（本轮新增 2）：`FlappingHealth` 验证单次 export 使用同一 health snapshot，lifecycle/counter/gauge sink failure matrix 验证首错短路；`nlos-system-control` 相关 integration tests 与 typed catalog 通过，详见 [B-TASK-006M](../evidence/stage-b/b-task-006m-recovery-metrics-export.md)。限制：具体 OpenMetrics/ETW/signpost adapter、scrape auth/retention/alert rule 和生产 metrics sink 尚未完成。

### 4.46 Dual-authority VFS / process crash fault matrix（B-TASK-006N）

- TaskAuthority 与 ArtifactAuthority 可分别接入真实 SQLite fault VFS；Artifact `IOERR`、Task `SQLITE_FULL` 均返回对应 typed authority failure，且只保留已提交前缀。
- Task 侧 `PowerLossAfter` 的表面成功在连接死亡/重开后不会制造 durable nested Receipt；Artifact 已发布前缀可被重放并 finalize。
- 独立子进程在 Artifact 已发布、Task 尚未记账时被强制终止；重开后的 TaskAuthority-owned worker startup scan 收敛到唯一 terminal receipt。
- `restart_convergence` 共 11 项 integration tests 通过，详见 [B-TASK-006N](../evidence/stage-b/b-task-006n-dual-authority-vfs-process-fault-matrix.md)。限制：不是实际硬件掉电/跨机器原子性/三平台证据；coordinator 仍依赖各 authority 的 durability contract。

### 4.47 Durable TaskSnapshotReceipt（B-TASK-006O）

- schema v10 持久化 immutable snapshot receipt 与 ordered/unique authority checkpoint Receipt 集，并绑定 head/history/fence、builder/version、dependency closure、resolver/iteration、consistency、authority/key/signature bytes。
- 新 receipted attempt 入口将 receipt ID 写入 attempt；重启可精确回读，legacy/receipted replay 不可互换，迁移不会给旧 attempt 发明证明。
- `MIXED_NON_SETTLEABLE` 可保存但不能授权 attempt；3 项新 integration tests 与既有 v1–v9 迁移链通过，详见 [B-TASK-006O](../evidence/stage-b/b-task-006o-durable-task-snapshot-receipt.md)。限制：真实 snapshot builder/checkpoint 查询、验签、canonical CBOR preimage 与完整 causal content 尚未完成。

### 4.48 Shared nominal identity spine（B-TASK-006P）

- `nlos-types` 补齐 TaskWriteSet 前置链所需的 typed ID：对象身份使用 16-byte nominal ID；`SemanticEventId` 按 v0.5 §16.1 使用 32-byte SHA-256 event identity。
- `TaskGroupId`、`EffectSlotId`、`EffectPermitId` 不再由 `nlos-task` 重复定义；crate root 继续兼容重导出共享类型。
- workspace check、`nlos-types`/`nlos-task` tests、workspace clippy 与 fmt 通过，详见 [B-TASK-006P](../evidence/stage-b/b-task-006p-shared-nominal-identity-spine.md)。限制：这不是 authority 实现，SABI/多语言生成和完整 TaskWriteSet 仍未完成。

### 4.49 Durable execution binding authority（B-PROCESS-001）

- 新增 `nlos-process` SQLite reference authority，由 authority 分配 Process/AgentInstance/IsolationDomain identity 与 fencing token；不接受调用者自报这些身份。
- Domain rotate 与 Process restore 都执行 generation CAS；restore 同步推进 Process/AgentInstance generation，active readback 逐位验证 Process 和 Domain 当前 fence。
- 5 项 integration tests 覆盖 replay/conflict、重启、Domain rotation、restore 双 generation 围栏和 DDL immutability，详见 [B-PROCESS-001](../evidence/stage-b/b-process-001-durable-execution-binding-authority.md)。限制：不是完整 BirthDecision 或 host supervisor，未接 Resource/Capability/Task prepare、真实平台进程和 fault VFS。

### 4.50 Driver / Reservation binding authority（B-RESOURCE-001）

- 新增 `nlos-resource` SQLite reference authority，由 authority 分配 Driver/Device/Quote/Reservation identity、driver fence 与 activation token。
- reserve 在同一事务完成 AVAILABLE 扣减和 immutable Operation binding；exact replay 不重复扣款，余额不足不留下半状态。
- permit readback 只接受 RESERVED + current Driver fence；activate 一次性写 immutable Receipt，Driver rotation 围栏旧 binding。5 项 integration tests 通过，详见 [B-RESOURCE-001](../evidence/stage-b/b-resource-001-driver-reservation-binding-authority.md)。限制：不是完整多维 Resource Manager/Ledger 或真实 Driver enforcement。

### 4.51 Principal / ControlDomain / signing-key authority（B-IDENTITY-001）

- 新增 `nlos-identity` SQLite WAL/FULL reference authority；可信本地 bootstrap 原子分配 Principal、单成员 ControlDomain、identity snapshot 与 Ed25519 public-key identity，不接受调用者自报这些稳定 ID。
- signing key 持久绑定 Principal、ControlDomain、用途、有效期、generation 与撤销状态；撤销同时执行 key generation 与 identity snapshot 双 CAS，旧 snapshot/key version 保持不可变且可按精确 snapshot 回读。
- Semantic admission 验签接口按 `SHA-256("llmos/semantic-signature/v1" || EventId)` 执行 strict Ed25519 verification，并 fail-closed 区分 binding、purpose、validity、revocation 与 signature failure。
- 5 项 integration tests 覆盖 bootstrap/restart/replay、真实签名与反例、双 fence 撤销/restart/history、idempotency/validity conflict 和 DDL immutability，详见 [B-IDENTITY-001](../evidence/stage-b/b-identity-001-principal-key-authority.md)。限制：这是本地 trusted-bootstrap reference slice，不包含认证 session/attestation、私钥 Keychain custody、多成员 ControlDomain merge/split、key rotation、可信时钟、Capability authority 或故障注入。

### 4.52 Durable Capability attenuation authority（B-CAPABILITY-001）

- 新增 `nlos-capability` SQLite WAL/FULL reference authority；root issue 通过 Identity authority 解析 issuer/holder，authority 分配 Capability identity，调用者不能靠自报 `CapabilityId` 建立权力。
- delegation 机械校验 parent holder、current generation/完整 ancestor chain、`DELEGATE` right，并要求 rights、target scope、purpose、validity、call-limit 和 remaining depth 单调衰减；每次 issue/delegate 产生 immutable Receipt。
- revoke 由 issuer/holder 驱动 generation CAS；child 持久绑定 parent generation，因此任一祖先撤销或换代都会使整条后代链 fail-closed。
- Semantic reference monitor 只接受 `IdentityAuthority::verify_semantic_signature` 返回的不可外部构造 signer proof，再逐位校验 holder ControlDomain、target、right、purpose、time 与 ancestor fences。6 项 integration tests 通过，详见 [B-CAPABILITY-001](../evidence/stage-b/b-capability-001-durable-attenuation-authority.md)。call-limit 消费账本见 [B-CAPABILITY-002](../evidence/stage-b/b-capability-002-call-limit-ledger.md)；Namespace zero-padded 前缀子树 narrowing 见 [B-CAPABILITY-003](../evidence/stage-b/b-capability-003-namespace-hierarchy.md)（Task 仍 exact match；crate 只验证前缀关系，无 authority 侧派生 API）。

### 4.53 Durable Assertion admission authority（B-SEMANTIC-001）

- 新增 `nlos-semantic` SQLite WAL/FULL append-only authority；严格 decode + re-encode v1 Assertion deterministic CBOR，按 `SHA-256("llmos/semantic-event/v1" || canonical_unsigned_event)` 重算 32-byte EventId，并独立验证 content digest。
- append 顺序校验 Identity actual signature/key validity、Process current generation、Capability holder/scope/right/purpose/time、committed lineage 与 effective taint；同 EventId exact bytes 跨重启 replay 原 Receipt，已提交事件在后续 revoke 后仍可 replay，新事件 fail-closed。
- content/event/signature/log/lineage、store-key 实签的 DURABLE AdmissionReceipt 与 durable outbox 在同一事务提交；store signer signature 再经 Identity authority 验证，失败回滚全部行。
- 6 项 integration tests 覆盖 canonical 反例、durable admission/replay/store signature、跨 authority 失败回滚、dangling lineage/taint、revoke replay boundary 与 DDL append-only，详见 [B-SEMANTIC-001](../evidence/stage-b/b-semantic-001-durable-assertion-admission.md)。限制：当前只支持 Assertion；Process binding 尚未关联 Principal，FACT_FROM_TOOL evidence 仅检查存在字段而未接 Driver Receipt authority。

### 4.54 Canonical IntentSpec body identity（B-SEMANTIC-002A）

- 新增 bounded deterministic-CBOR `IntentSpecBody` profile；goal、criteria、constraints、criticality、settlement 与 extensions 全部进入 `SpecBodyDigest`，criterion 按重算 `CriterionId` 规范排序。
- AUTOMATIC settlement 必须绑定完整、非空 HARD set 的 `HardCriteriaDigest`；quorum、HARD MODEL/HUMAN policy、capability allow/forbid 集和 extension criticality 均 fail-closed。
- 5 项新增 tests 与原 6 项 Semantic tests 通过，详见 [B-SEMANTIC-002A](../evidence/stage-b/b-semantic-002a-canonical-intent-spec-body.md)。限制：ResourceVector/ArtifactSelector/policy 尚为 immutable digest reference；SPEC envelope 与 durable admission 尚未接通。

### 4.55 Durable SpecEvent admission（B-SEMANTIC-002B）

- SPEC envelope 绑定完整 canonical `IntentSpecBody` 与重算 `SpecBodyDigest`，EventId 同时覆盖 issuer/scope/nonce/time/lineage/execution/domain/key；不能用旁表漂移 body。
- `append_spec` 复用 Identity/Process/Capability/lineage/taint gates，并把 spec body/event/signature/log/edges、signed DURABLE AdmissionReceipt 与 outbox 原子提交；精确 replay 跨重启返回原 Receipt。
- schema v2 用 tagged XOR 区分 Assertion ContentDigest 与 SpecBodyDigest，`spec_bodies` append-only；真实 v1 Assertion/Receipt/lineage store 无损迁移并通过 FK 检查。15 项 Semantic tests 通过，详见 [B-SEMANTIC-002B](../evidence/stage-b/b-semantic-002b-durable-spec-event-admission.md)。

### 4.56 TaskStore self-participant registry（B-TASK-007A）

- schema v11 由 TaskAuthority 分配 durable TaskStore participant identity；Task 注册同事务建立 generation 1 OPEN registry、完整 root 与 immutable create Receipt，不接受调用者自报 self endpoint。
- CommitPermit issuance 同一 transaction CAS freeze registry 并逐位绑定 generation/root；exact replay 保留原 binding，旧 permit 闭合后的新竞争创建 successor generation/prior-root chain，不原地解冻历史 registry。
- 3 项新增 integration tests 与原 `nlos-task` 全套测试通过，详见 [B-TASK-007A](../evidence/stage-b/b-task-007a-self-participant-registry.md)。限制：当前只覆盖 TaskStore self participant；外部 endpoint proof、registration CAS、EffectPermit/Receipt binding 与 takeover fence 尚未实现。

### 4.57 Artifact/Semantic authority endpoint proofs（B-TASK-007B1）

- Artifact schema v3 为每个 head 建立 authority-assigned immutable participant identity/generation/Receipt，新建同事务写入、既有 Artifact 迁移回填；Semantic schema v3 建立 durable singleton admission endpoint proof。
- 两个 authority 提供 typed readback，proof 跨重启逐位稳定且 storage trigger 禁止 UPDATE/DELETE；完整旧结构可安全重盖 migration version，部分结构 fail closed。
- Artifact/Semantic 全套测试与 Clippy 通过，详见 [B-TASK-007B1](../evidence/stage-b/b-task-007b1-authority-endpoint-proofs.md)。限制：TaskAuthority 尚未在线验证/注册这些 proof；跨进程签名/attestation 与其余 endpoint 类型未实现。

### 4.58 TaskAuthority verified participant registration CAS（B-TASK-007B2）

- TaskAuthority 的 Artifact/Semantic 注册 API 直接回读具体 owning authority，不接收 caller-supplied participant tuple；proof 失败在 Task transaction 前返回 typed source error且零变更。
- 新 endpoint 以 expected generation/root + OPEN state 做 `BEGIN IMMEDIATE` CAS，旧 generation 进入 SUPERSEDED，新 generation/root 覆盖稳定排序全集；duplicate 收敛 replay、stale/frozen 均 fail closed。
- `nlos-task` participant integration tests 增至 5 项并通过，详见 [B-TASK-007B2](../evidence/stage-b/b-task-007b2-verified-participant-registration.md)。限制：Driver/Resource/Channel endpoint、operation prepare→activate、EffectPermit/Receipt binding 与 takeover fence 未实现。

### 4.59 Driver gateway / Resource-Ledger endpoint proofs（B-TASK-007C1）

- Resource schema v2 为 Driver gateway 建立稳定 participant identity + 逐 Driver generation Receipt，为 ResourceAccount 建立 Resource/Ledger identity/generation/Receipt；注册/rotation/account 创建与 proof 同事务。
- v1 migration 为全部既有 generation/account 回填 proof，partial coverage fail closed；typed readback、跨重启稳定与 DDL immutability 已验证。
- `nlos-resource` integration tests 从 5 项增至 7 项并通过，详见 [B-TASK-007C1](../evidence/stage-b/b-task-007c1-resource-endpoint-proofs.md)。限制：Task registry 接线、Channel endpoint、跨进程 attestation 与 operation prepare→activate 未实现。

### 4.60 TaskAuthority verified Driver/Resource registration（B-TASK-007C2）

- TaskAuthority 直接回读 ResourceAuthority，只接收 Driver/Account stable ID 与 expected generation；proof/计划 generation 不匹配在 Task transaction 前 typed fail closed、零 registry 变更。
- 同一 Driver participant identity 的严格更高 generation/new Receipt 以 OPEN registry CAS 替换旧 tuple而不增加 cardinality；旧/相同 generation 冲突、duplicate replay 与 restart 已验证。
- participant integration tests 增至 6 项并通过，详见 [B-TASK-007C2](../evidence/stage-b/b-task-007c2-verified-resource-registration.md)。限制：operation prepare→activate、planned endpoint seal、EffectPermit/Receipt binding、Channel endpoint 与 takeover fence 未实现。

### 4.61 EffectPermit / Task Receipt participant binding（B-TASK-007D1）

- Task schema v12 将 CommitPermit 冻结的 participant registry generation/root 逐位复制到新 EffectPermit 与 permit-backed Task commit/closure Receipt；历史记录不伪造 proof，unbound legacy permit 的新权威 mutation typed fail closed。
- EffectPermit issuance、dispatch、legacy/v3 finalize、permit closure 与 Artifact-only finalize 均在线回读当前 frozen registry；dispatch 还校验 EffectPermit→CommitPermit copy，Receipt/effect replay 拒绝 parent/copy 漂移。
- participant integration tests 增至 7 项，`nlos-task` 全测试与 Clippy 通过，详见 [B-TASK-007D1](../evidence/stage-b/b-task-007d1-participant-binding-propagation.md)。限制：complete TaskWriteSet/planned endpoint seal、term/takeover coverage、完整 CommitReceipt evidence 与跨进程 attestation 未实现。

### 4.62 authority-verified snapshot/read-set seal（B-TASK-008A）

- TaskAuthority 只接受已持有 `TaskSnapshotReceipt` 的 attempt，并在同一事务中复验 snapshot、TaskHead、当前 TaskGroup binding 与 OPEN participant registry；未收据 attempt、混合不可结算 snapshot 或漂移 binding 均 fail closed。
- Artifact read set 不接受 caller-supplied digest 作为事实：seal 前逐项回读 ArtifactAuthority 当前 head，按 artifact ID 排序计算 canonical artifact-read root，再与 snapshot/head/fence/group/participant binding 计算 canonical write-set root；schema v13 的 immutable parent/child tables 与 migration partial-schema fail-closed 已验证。
- 同一 idempotency key + root 可逐位 replay；不同 root、重复 artifact、revision/digest 漂移均 typed reject。CommitPermit 若携带该 root，会自动消费同一 sealed record 并复验 registry binding 后冻结 participant registry。
- `nlos-task` 全测试通过（本地 macOS/arm64）。这是 authority-verified snapshot/read-set 的 PARTIAL PASS，不声称 complete TaskWriteSet：Process/Agent/Isolation、Semantic append/control、Resource/Reservation、planned endpoint、effect set 与 write publication 尚未进入该 seal。

### 4.63 Process/AgentInstance/IsolationDomain binding（B-TASK-008B1）

- `nlos-process` 为当前 active Process binding 提供 owner-derived endpoint proof：participant identity 稳定绑定 ProcessId，participant generation 与 admission Receipt 随 Process generation/fence 变化；旧 IsolationDomain fence 或旧 Process generation 的 proof readback fail closed。
- TaskAuthority 新增 Process participant registration：直接回读 ProcessAuthority 的 task/attempt/generation、active Process/AgentInstance/IsolationDomain 全字段和 endpoint proof，拒绝把其他 TaskAttempt 的 Process 注册进当前 registry；registry 必须保持 OPEN，seal 不会在背后扩展 participant 集。
- schema v14 新增 immutable `task_write_set_process_bindings` child，schema v15 原子重建 participant type check（1–6 → 1–7）以纳入 ProcessBinding；历史 registry/TaskWriteSet rows 逐字复制，不伪造旧 Process 事实。
- 带 Process binding 的 seal 将 owner-read binding、endpoint proof、snapshot/head/group/participant/artifact roots 一并纳入 canonical write-set root；重启回读、owner mismatch、stale domain/process fence、未预注册 endpoint 和 idempotent replay 均有 typed coverage。`nlos-task`/`nlos-process` 测试与 workspace Clippy 通过。
- 仍为 PARTIAL PASS：ProcessAuthority 尚非完整 BirthDecision/跨 authority prepare→activate，也未接入 Semantic/Resource planned bindings、Channel、effect/publication 或跨 term takeover。

### 4.64 Semantic/Resource owner readback（B-TASK-008B2）

- Semantic read dependencies 逐项由 `SemanticAuthority::inspect_event` 回读，并校验 immutable event log sequence 与 canonical unsigned-event digest；重复 event、log/digest 漂移或缺少 Semantic admission endpoint pre-registration 均 typed fail closed。
- Resource Reservation dependencies 逐项由 `ResourceAuthority::inspect_permit_binding` 回读，只接受当前 Driver fence 下的 `RESERVED` binding，并校验 caller 期待的 Call/Operation/Quote；owner 返回的 account/quote/call/operation/driver/device/generation/fence/upper-bound 进入 immutable child 与 canonical resource root，activation token 不进入 write-set。
- seal 要求 Semantic admission participant、Driver gateway participant、Resource/Ledger participant 均已存在于同一 OPEN registry；schema v16 新增 immutable Semantic/Resource child tables 与 root columns，旧 schema v0–v15 迁移保留历史事实且 partial schema fail closed。
- `nlos-task` integration tests 覆盖 Semantic event readback、Resource RESERVED readback、owner mismatch、duplicate/read conflict、registry pre-registration、restart replay；workspace Clippy 与 `nlos-task` tests 通过。
- 仍为 PARTIAL PASS：Semantic publication Admission/Durability Receipt、Resource activation/consume/finalize、跨 authority prepare→activate、planned effect/publication、phantom/range serializability 和完整 TaskWriteSet 尚未完成。

### 4.65 sealed TaskWriteSet planned-effect binding（B-TASK-008C1）

- `TaskWriteSetRequest.planned_effects` 现在由 TaskAuthority 在 seal 时校验并持久化到 schema v17 immutable child；父行保存 canonical `effect_set_root`，child 记录有序 effect descriptor、derived identity 和成功/条件/action digests，update/delete 由 immutable triggers 拒绝。
- 带 planned effect 的 sealed write set 使用 v3 write-set root，将 effect root 纳入 canonical extended domain；无 effect 的 v0–v16 历史行继续保留 v1/v2 root domain 与零 effect root，迁移的 parent/child/trigger partial schema fail closed。
- `CommitPermit` 若命中 sealed write-set root，必须逐位匹配 stored planned-effect vector、effect root、task generation 与 write-set root；不同 effect、篡改 child、重启后漂移和 replay substitution 均 typed reject。`nlos-task` participant 11 项、全 crate 测试与 Clippy 通过，详见 [B-TASK-008C1](../evidence/stage-b/b-task-008c1-planned-effect-write-set-binding.md)。
- 仍为 PARTIAL PASS：没有 per-effect operation/driver/channel endpoint 或 reservation linkage，也没有 Semantic/Artifact publication plan、Semantic durability、Resource activation/consume/finalize、跨 authority prepare→activate、phantom/range serializability 或完整 TaskWriteSet；为兼容 B-TASK-002/003，未命中 sealed row 的 legacy planned-effect permit path 仍存在。

### 4.66 planned effect owner endpoint binding（B-TASK-008C2A）

- `TaskWriteSetEffectEndpointRequest` 将 planned slot 的 endpoint 限定为 Artifact head、Semantic admission、Process binding、Driver gateway 或 Resource ledger；TaskAuthority 直接从对应 owner authority 回读 participant ID、generation 和 admission Receipt，caller 不得注入 proof tuple。
- schema v18 新增 immutable `task_write_set_effect_endpoints` child 与 `effect_endpoint_set_root`；endpoint root 纳入 v4 write-set root。迁移保留历史 v1/v2/v3 roots，parent/child/trigger partial schema fail closed。
- seal 要求 endpoint 已存在于同一 OPEN participant registry；permit issuance 重算 endpoint root，并确认所有 endpoint proof 仍在待冻结 registry 中。`nlos-task` participant 11 项、全 crate 测试与 Clippy 通过，详见 [B-TASK-008C2A](../evidence/stage-b/b-task-008c2a-effect-endpoint-binding.md)。
- 仍为 PARTIAL PASS：没有 per-effect Action/Operation/Driver invocation、Channel/Topic、Semantic target/publication receipt、Artifact publication plan/receipt 或 Resource activation/finalize；当前不强制每个 planned effect 至少声明一个 endpoint，legacy 无 sealed row planned-effect path 仍存在。

### 4.67 Artifact proposed-write 与 publication plan binding（B-TASK-008C2B）

- `TaskWriteSetRequest.artifact_writes` 现在由 TaskAuthority 在 seal 时逐项回读 ArtifactAuthority 当前 head，校验 `expected_head_revision`、`proposed_revision = expected + 1`、Artifact head endpoint proof 与 OPEN participant registry membership；声明内容摘要/大小只作为待发布 proposal，不冒充已发布事实。
- schema v19 新增 immutable `task_write_set_artifact_writes` child 与 `artifact_write_set_root`；schema v20 重建历史 Artifact plan parent，解除旧的 `artifact_plan_root = write_set_root` 约束，使 permit-bound TaskWriteSet root 与含 staging identity 的 publication-plan root 可分别持久化。两类 root 都在 load/permit-time 重算校验，child update/delete 继续 fail closed。
- `plan_artifact_commit` 对命中 sealed root 的请求严格比对 ArtifactId、目标 revision、摘要和大小，忽略 permit 后才确定的 staging ID；durable plan 的 `write_set_root` 仍绑定 permit root，ArtifactAuthority staging 使用同一 root。命中 sealed Artifact write 的 effectful permit 可进入 Artifact publication authorization，但 terminal finalize 仍保留 effectful-plan guard。
- 新 participant integration test 覆盖 seal → effectful permit → mismatch reject → matching plan → post-permit stage → authorization；nlos-task 全测试、workspace 全目标测试、fmt 与 Clippy 通过，详见 [B-TASK-008C2B](../evidence/stage-b/b-task-008c2b-artifact-write-publication-binding.md)。
- 仍为 PARTIAL PASS：Semantic publication Admission/Durability receipt、Artifact publication receipt consumption、Resource activation/consume/finalize、per-effect operation/Channel linkage、legacy 无 sealed row 收敛、跨 authority prepare→activate 与 complete TaskWriteSet 尚未完成；下一门为 `B-TASK-008C2C` Semantic append declaration，再后续进入 `B-TASK-008C2D` durable publication/finalization。

### 4.68 Semantic 追加声明与直接耐久收据绑定（B-TASK-008C2C）

- `TaskWriteSetRequest.semantic_appends` 现在由 SemanticAuthority owner readback：逐项校验 event log 存在、caller target scope 与 event envelope scope 逐位一致，并只接受 `required_durability = Durable` 与直接 `AdmissionReceipt.durability = Durable`；receipt ID 由 owner 返回后持久化，caller 不能注入。
- Semantic read/append 均复用 authority endpoint proof 与 OPEN participant pre-registration。schema v21 新增 immutable `task_write_set_semantic_appends` child、`semantic_append_set_root` 与 update/delete triggers；含追加声明的 seal 使用 v6 write-set root，load/replay/permit issuance 重算并校验 child/root，历史无追加声明 rows 保留 v1–v5 root 语义。
- Participant integration test 覆盖 direct durable receipt readback、target mismatch fail-closed、append root、重放/permit root binding；新增 [B-TASK-008C2C](../evidence/stage-b/b-task-008c2c-semantic-append-binding.md)。
- 仍为 PARTIAL PASS：本切片没有消费 `DurabilityReceipt`、semantic outbox acknowledgement 或最终 publication receipt，因此不能把 required Semantic event 视为已 `COMMITTED`；Semantic/Artifact final publication、Resource activation/consume/finalize、per-effect operation/Channel linkage、legacy 无 sealed row 收敛、跨 authority prepare→activate 与 complete TaskWriteSet 尚未完成；下一门拆为 `B-TASK-008C2D` durable publication/finalization 与剩余字段。

### 4.69 Semantic DurabilityReceipt 观察与可选绑定（B-TASK-008C2D）

- `SemanticAuthority::inspect_durability_receipt(event_id, receipt_id)` 新增精确 owner readback；TaskWriteSet append 可声明可选 `durability_receipt_id`，TaskAuthority 必须从 SemanticAuthority 回读匹配 event 的 immutable receipt，不能把 caller ID 当作事实。
- schema v22 为 Semantic append child 增加 nullable durability receipt ID。无该字段的历史 v21 rows 保留 append-root v1；至少一个 append 带 receipt 时切换 append-root v2，并把每项 receipt presence/ID 纳入 permit-bound write-set root。迁移、load、replay、permit issuance 均 fail closed 校验。
- participant test 覆盖 raw durability proof、owner mismatch/缺失拒绝、重放与重启回读；详见 [B-TASK-008C2D](../evidence/stage-b/b-task-008c2d-semantic-durability-observation.md)。
- 仍为 PARTIAL PASS：本切片没有实现 checkpoint producer、Semantic publication transaction/finalize 或把 outbox/receipt 自动推进为 `COMMITTED`；Artifact publication receipt consumption、Resource activation/consume/finalize、per-effect operation/Channel linkage、legacy 无 sealed row 收敛、跨 authority prepare→activate 与 complete TaskWriteSet 仍未完成；下一门为 `B-TASK-008C2E` publication receipt/finalization boundary。

### 4.70 Semantic 收据终结前权威复核（B-TASK-008C2E）

- 新增 `SqliteTaskAuthority::finalize_commit_v3_with_semantic_authority`：Issued permit 按 sealed `write_set_root` 取回 `TaskWriteSet`，在 Task CAS 前由 SemanticAuthority 逐项复核 event scope、`AdmissionReceipt` identity/log sequence/durability，以及已声明的 immutable `DurabilityReceipt` identity；缺失或不一致均 fail closed。
- Closed/Quarantined permit 不重复访问 Semantic owner，继续走既有 terminal replay/tombstone 语义；针对带 Semantic append + DurabilityReceipt 的 participant fixture 已验证 guarded commit 与精确 replay。
- 明确 guard 只复核已有 authority facts，不 ack `semantic_outbox`、不生成 checkpoint/publication receipt、不扩展 `TaskCommitReceipt` 为已发布声明；direct-Durable AdmissionReceipt 与可选 DurabilityReceipt 两条局部路径继续保持。
- 详见 [B-TASK-008C2E](../evidence/stage-b/b-task-008c2e-semantic-finalization-guard.md)。仍为 `PARTIAL_PASS`：下一门是 Semantic publication receipt producer/consumer 与 `TaskCommitReceipt.semantic_publications` 接线，Artifact/Resource/Operation/Channel 及完整 TaskWriteSet 仍未完成。

### 4.71 Semantic admission-policy 声明与 owner 绑定（B-TASK-008C2F）

- `TaskWriteSetSemanticAppendRequest` 现在必须声明 `expected_admission_policy_digest`；seal 逐项回读 Semantic `AdmissionReceipt.authz_policy_digest` 并做 exact match，policy mismatch fail closed。
- schema v23 为 Semantic append child 增加 nullable `admission_policy_digest`。新 seal 使用 append-root v3，将每项 policy presence/bytes 纳入 root；v1/v2 历史行保持 `NULL`，迁移不补造旧 policy 事实。
- load、replay、permit issuance、Semantic-aware finalize 与 participant fixture 均覆盖 root/owner policy 复核；详见 [B-TASK-008C2F](../evidence/stage-b/b-task-008c2f-semantic-admission-policy-binding.md)。
- 仍为 `PARTIAL_PASS`：Semantic checkpoint/publication receipt producer/consumer 与 `TaskCommitReceipt.semantic_publications` 仍需要架构决定，Artifact/Resource/Operation/Channel 及完整 TaskWriteSet 仍未完成。

### 4.72 Semantic admission outbox owner 回读（B-SEMANTIC-003）

- 新增 `SemanticAuthority::inspect_outbox`；按 event owner 回读 outbox transport 状态，并校验 event log、`AdmissionReceipt` 与 outbox 的 `log_seq`/`receipt_id` 逐位一致。
- `acknowledged_at_ms` 只表示 transport observation；该 API 不修改 outbox，也不把 ACK/intent 当作 checkpoint 或 publication proof。详见 [B-SEMANTIC-003](../evidence/stage-b/b-semantic-003-outbox-owner-readback.md)。
- 仍为 `PARTIAL_PASS`：outbox consumer/ACK writer、Semantic checkpoint/publication receipt、跨 authority finalize、`TaskCommitReceipt.semantic_publications` 及完整 TaskWriteSet 仍未完成。

### 4.73 Resource Reservation permit 前 owner 复核（B-TASK-008C2G-RES）

- 新增 `request_commit_permit_with_resource_authority`；对 sealed `TaskWriteSet` 的每个 Reservation 回读 owner 的 `RESERVED` 状态及 account、quote、call、operation、Driver/device、generation/fencing token、upper-bound，并在 participant registry freeze 前 fail closed。
- 错误 Resource authority 不会发放 permit；正确 authority 支持发放与相同请求 replay。该 API 不激活 Reservation、不消费 token，也不生成 Resource publication/finalization receipt。详见 [B-TASK-008C2G-RES](../evidence/stage-b/b-task-008c2g-resource-permit-owner-revalidation.md)。
- 仍为 `PARTIAL_PASS`：Resource activation/consume/finalize、publication receipt、跨 authority prepare→activate/complete、Semantic publication receipt producer/consumer、Artifact/Operation/Channel 及完整 TaskWriteSet 仍未完成；Semantic publication 主线仍需要明确 authority ownership。

### 4.74 Artifact head permit 前 owner 复核（B-TASK-008C2G-ART）

- 新增 `request_commit_permit_with_artifact_authority`；对 sealed `TaskWriteSet` 的每个 Artifact write 回读当前 head revision，要求仍等于 expected head 且 proposed revision 为连续下一版，并在 participant registry freeze 前 fail closed。
- 错误 Artifact authority 不会发放 permit；正确 authority 支持发放与相同请求 replay。该 API 不 stage/publish bytes，也不生成 Artifact publication receipt。详见 [B-TASK-008C2G-ART](../evidence/stage-b/b-task-008c2g-artifact-permit-owner-revalidation.md)。
- 仍为 `PARTIAL_PASS`：Artifact staging/publication receipt consumption、统一 TaskCommitReceipt publication 嵌套、跨 authority prepare→activate/complete、Semantic/Resource/Operation/Channel 及完整 TaskWriteSet 仍未完成。

### 4.75 Process binding permit 前 owner 复核（B-TASK-008C2G-PROCESS）

- 新增 `request_commit_permit_with_process_authority`；对 sealed `TaskWriteSet` 的 Process/AgentInstance/IsolationDomain binding 逐字段回读，并复核 owner endpoint proof 与 TaskAttempt 归属，在 participant registry freeze 前 fail closed。
- 错误 Process authority 不会发放 permit；正确 authority 支持发放与相同请求 replay。该 API 不修改 ProcessAuthority 状态。详见 [B-TASK-008C2G-PROCESS](../evidence/stage-b/b-task-008c2g-process-permit-owner-revalidation.md)。
- 仍为 `PARTIAL_PASS`：Process rotation/跨 authority prepare→activate、Semantic publication receipt、Artifact/Resource/Operation/Channel 及完整 TaskWriteSet 仍未完成。

### 4.76 Resource activation receipt owner 回读（B-RESOURCE-002）

- 新增 `ResourceAuthority::inspect_activation_receipt`；仅允许 ACTIVE Reservation 回读 immutable activation receipt，并逐项校验 Reservation 与 receipt 的 `activation_receipt_id`、`operation_id` 绑定。
- 未知、未激活、缺失 receipt 或绑定不一致均 fail closed；authority 重启后仍回读同一 receipt。详见 [B-RESOURCE-002](../evidence/stage-b/b-resource-002-activation-receipt-readback.md)。
- 仍为 `PARTIAL_PASS`：Task 消费/统一 `TaskCommitReceipt`、Resource CLOSING/finalize/refund、跨 authority prepare→activate、Operation/Channel 与完整 TaskWriteSet 仍未完成；strict consume high-water 见 B-RESOURCE-003。

### 4.77 Resource strict consume high-water（B-RESOURCE-003）

- schema v3 为 Reservation 增加 `usage_high_water_seq`/`usage_high_water`，并新增 immutable `reservation_consumption_receipts`；`consume` 只接受 ACTIVE、当前 Driver fence 和匹配 activation receipt。
- strict reference profile 拒绝零序列、同序列改写、usage 回退和超过 upper bound 的报告；相同报告重试回放原 `ConsumptionReceipt`，重启后可回读。详见 [B-RESOURCE-003](../evidence/stage-b/b-resource-003-consumption-high-water.md)。
- 仍为 `PARTIAL_PASS`：CLOSING/UNCERTAIN、effect-closed finalize/refund/risk ledger、late consume/rebate、多维资源及 TaskCommitReceipt resource/cost receipt 仍未完成；QUARANTINED freeze 已由 B-RESOURCE-004 补齐。

### 4.78 Resource QUARANTINED freeze（B-RESOURCE-004）

- schema v4 为 Reservation 增加 quarantine overlay 与 immutable `reservation_quarantine_receipts`；`quarantine` 在当前 Driver fence 和 activation binding 下原子记录冻结时 high-water，并阻止后续 consume。
- 缺少 endpoint/enforcement gateway 的 `effect_closed + final_usage + final_seq` 证明时，只能进入 QUARANTINED；余额不移动、reason digest 不被提升为 final proof。相同请求重放原 Receipt，冲突绑定/reason、重启回读和 DDL immutable 均有测试。详见 [B-RESOURCE-004](../evidence/stage-b/b-resource-004-quarantine-freeze.md)。
- 仍为 `PARTIAL_PASS`：CLOSING/FINALIZED、endpoint-signed final usage、reconciliation、双重记账 finalize/refund/risk ledger、late rebate、多维资源及 TaskCommitReceipt resource/cost receipt 仍未完成。

### 4.79 Semantic outbox owner ACK writer（B-SEMANTIC-004）

- `SemanticAuthority::acknowledge_outbox` 在 owner 事务内重新校验 Event/AdmissionReceipt/outbox 三元绑定，拒绝 admission 前 ACK、身份漂移和 ACK 时间回退；相同时间回放，更晚时间推进 transport high-water。
- `inspect_outbox` 补上 outbox 自身 `event_id` 一致性检查。ACK writer 不修改 event log、AdmissionReceipt 或 DurabilityReceipt，也不生成 checkpoint/publication proof。详见 [B-SEMANTIC-004](../evidence/stage-b/b-semantic-004-outbox-ack-writer.md)。
- 仍为 `PARTIAL_PASS`：跨进程 consumer 认证/租约、Semantic checkpoint/publication receipt、跨 authority finalize 与 `TaskCommitReceipt.semantic_publications` 仍未完成。

### 4.80 Operation owner endpoint proof/readback（B-OP-FENCE-002）

- `SqliteOperationStore::inspect_endpoint_proof` 先按 `OperationId + Generation` 回读 durable registration row，再派生 owner-bound `TaskParticipantId`、`participant_generation` 与 `admission_receipt_id`，并携带 owner Fiber 与 cancellation scope/generation。
- 旧 generation 或未知 Operation 在 proof 生成前 fail closed；authority 重启后对同一 handle 逐字段回读相同 proof。详见 [B-OP-FENCE-002](../evidence/stage-b/b-op-fence-002-operation-endpoint-proof.md)。
- 仍为 `PARTIAL_PASS`：Operation prepare→activate、跨进程签名/租约/attestation、Operation completion 与 Channel endpoint 仍未完成；TaskWriteSet/participant registry 接线见 `B-TASK-008C2G-OP`。

### 4.81 Operation endpoint 接入 TaskWriteSet 与 participant registry（B-TASK-008C2G-OP）

- schema v24 将 `OperationBinding` 加入 per-effect endpoint kind（1..6）与 participant type（1..8），迁移通过新表复制保留历史行和 immutable triggers；已存在的 v24 表在旧版本回迁测试中可安全识别，不重复重写。
- 新增 Operation owner proof participant registration、Operation-aware TaskWriteSet seal，以及 permit freeze 前的 Operation proof revalidation；proof 必须来自 durable `OperationId + Generation` readback，且 participant 已在 OPEN registry 中。无 Operation authority、旧 generation、错误 proof 或 registry 缺失均 fail closed；相同请求 replay 保持原 durable decision。
- 组合 API 可同时复核 Artifact/Process/Resource/Operation；该切片不启动 Operation、不 dispatch/complete、不实现 Channel，也不消费任何 publication receipt。详见 [B-TASK-008C2G-OP](../evidence/stage-b/b-task-008c2g-operation-endpoint-binding.md)。
- 仍为 `PARTIAL_PASS`：Operation prepare→activate/dispatch、跨进程认证、Channel endpoint、Semantic/Artifact/Resource publication receipt 与统一 `TaskCommitReceipt` 仍未完成。

### 4.82 Semantic publication receipt producer（B-SEMANTIC-005）

- Semantic schema v4 新增 immutable `semantic_publication_receipts`，以唯一 `(TaskId, CommitPermitId, EventId)` 绑定 owner-derived receipt；update/delete 与 partial schema 均 fail closed。
- `SemanticAuthority::publish_semantic_publication` 在同一 owner transaction 重新读取 Event scope、Durable AdmissionReceipt 和可选 DurabilityReceipt；不 ACK outbox、不修改既有 Semantic facts。
- `semantic_checkpoint_after` 是当前 append-only `event_log` 前缀的确定性本地 digest；receipt identity、exact replay、错误 target/receipt 拒绝与 authority restart readback 已覆盖。详见 [B-SEMANTIC-005](../evidence/stage-b/b-semantic-005-publication-receipt-producer.md) 与 [ADR-0006](./adrs/0006-semantic-publication-receipt-owner.md)。
- 仍为 `PARTIAL_PASS`：TaskAuthority consumer 已由 `B-TASK-008C2G-SEM` 接线，单 authority lease 已覆盖 mixed、Semantic-only high-level 与 same-term adoption/reconcile terminal path，并增加新 term 的 local `FROZEN_FOR_TAKEOVER` fence pre-gate、schema v30 immutable local fence receipt/exact local fence-set root、schema v31 lease-bound local assignment baseline、schema v32 pending takeover receipt prefix、schema v33 per-endpoint barrier observation 与 schema v34 canonical exact-fence member manifest；跨 authority prepare/consume/recovery、NLOS principal/attestation、远端 barrier 验证/完成、successor assignment 激活、跨 term adoption、Trust View/vector checkpoint 与多 Cell 仍未完成。

### 4.83 TaskAuthority Semantic publication consumer（B-TASK-008C2G-SEM）

- schema v25 新增 immutable Semantic commit plan/receipt 表；`plan → authorize → partial/READY consume` 只接受 sealed `TaskWriteSet.semantic_appends`，并在消费时重新读取 `SemanticAuthority` owner receipt。
- Semantic-only permit 的完整 receipt set 在一个 TaskAuthority transaction 内关闭 permit、推进 TaskHead/attempt、写入既有 Task receipt，并返回 nested `SemanticTaskCommitReceipt.semantic_publications`；重启后精确回放不重写 receipt。
- v3 required `EffectClosedSuccess` 现在必须提供 slot/Receipt-bound success assertion digest；TaskAuthority 重读闭合 EffectReceipt 并校验 task/permit/slot/logical-effect 与 `success_criteria_digest`，错误摘要 fail closed。
- 新增 `finalize_commit_v3_with_semantic_publications`：复用既有 Effect slot terminal evaluation/history append，并在同一 TaskAuthority transaction 内 CAS `READY → FINALIZED`、关闭 permit、推进 TaskHead/attempt；Effect 未闭合时不写入任何 terminal 子事实。Semantic-only API 对含 Effect slot 的 permit 仍 fail closed。
- 新增 `finalize_semantic_commit_with_authority_lease`：Semantic-only high-level 首次终结对 lease-bound permit 强制校验同一 live authority lease；缺少 lease 或 binding 漂移 fail closed，已 `FINALIZED` 的计划仍可在重启后精确 replay。
- Task group publication-in-flight fence 已同时覆盖 Artifact/Semantic plan；错误 owner binding、checkpoint、target、Admission/Durability receipt 与 immutable child UPDATE 均 fail closed。详见 [B-TASK-008C2G-SEM](../evidence/stage-b/b-task-008c2g-semantic-publication-consumer.md)。
- 仍为 `PARTIAL_PASS`：跨 authority prepare/finalize 的完整故障矩阵、owner publication crash recovery、外部 provider proof/attestation、Trust View/vector checkpoint、多 Cell 与完整 TaskWriteSet 仍未完成。

### 4.84 Semantic publication cross-authority restart coordinator（B-TASK-008C2G-COORD）

- schema v35 修复 barrier observation 的审计缺口：新行持久化 `barrier_receipt_digest` 并在重启后精确读回；旧 schema 行不伪造 digest，仍保持 `NULL`。

- `SemanticCommitCoordinator` 已把 Semantic-only plan 的 `PLANNED → PUBLISHING → READY → FINALIZED` durable prefix 串起来；每个步骤只调用对应 owner authority，TaskAuthority 仍是 plan/receipt 的唯一 durable consumer。
- `inspect_semantic_commit_expectations` 从 sealed `TaskWriteSet` 派生发布声明，`list_incomplete_semantic_commit_plans` 提供稳定 bounded scan；重启后可从 `PUBLISHING`/`READY` 继续，显式 replay 返回同一 nested receipt。
- 新增 `semantic_pending_restart_scan.rs`：owner publication 已提交而 TaskAuthority 进程退出后，重开 TaskAuthority 仅通过公开 `converge_pending` 从 durable plan/expectation 重建 owner replay、消费 Task receipt 并完成 `FINALIZED`；5 项测试通过，未引入新的事实源或 caller 注入的 plan data。
- TaskAuthority 写失败后的 owner publication exact replay 与 prefix 收敛已有 SQLite abort/VFS 局部证据；schema v26 又持久化 mixed finalize envelope，使 coordinator 可在重启后重建 v3 request；EffectClosedSuccess 也已有本地 slot/Receipt-bound proof binding；schema v27 增加单 authority durable lease/term/fencing primitive，schema v28 再把 opt-in binding 接入 CommitPermit 签发、plain v3 finalize、pre-effect close、mixed Effect + Semantic persisted-envelope finalize/replay 与 Semantic-only high-level finalize，schema v29 再把同一 live lease 接入 adoption/reconcile，并增加 local `FROZEN_FOR_TAKEOVER` takeover-fence pre-gate；schema v30 持久化 immutable local fence receipt，并在 durable participant mapping 完整时固定 frozen registry ∪ locally durable outstanding-operation participant 的 exact local roots，映射不完整则保留 NULL；schema v31 为 lease-bound permit 建立 immutable local assignment baseline，schema v32 再把旧 assignment 置 `TakeoverPending` 并持久化 pending takeover receipt prefix，schema v33 再记录绑定 exact local root 的逐 endpoint barrier observation，schema v34 再持久化 canonical exact-fence member manifest，并提供只读 coverage view，但不激活 successor；以测试证明缺少 lease 时 fail closed、binding 持久化/不可变、resolved replay 可重放、新 term fence CAS 只推进一次 control epoch、assignment/receipt/barrier observation/member manifest/coverage view 进入 durable prefix 并在重启后保持。详见 [B-TASK-008C2G-COORD](../evidence/stage-b/b-task-008c2g-semantic-coordinator.md)。仍为 `PARTIAL_PASS`：NLOS principal/attestation、远端 barrier 验证/完成、successor assignment 激活、跨 term adoption、故障矩阵三平台复验、外部 provider proof/attestation、Trust View/vector checkpoint、多 Cell 与完整 TaskWriteSet 仍未完成。

### 4.85 takeover fence 表组故障注入矩阵（B-TASK-008C2G-FAULT）

- schema v27–v35 的 lease/takeover 表组（`task_authority_leases`/`task_authority_lease_history`、`task_authority_takeover_fence_receipts`、`task_authority_assignments`、`task_authority_takeover_receipts`、`task_authority_takeover_barrier_receipts`（v35 digest）、`task_authority_takeover_fence_members`）接入 PoC-0003 对齐的 F1–F4 矩阵，7 项测试全绿，`nlos-task` 零 `src/` 改动。
- F1 kill-9 中断：mid-tx 幻影 fence receipt（真实 registry binding，若存活撞 UNIQUE）/member/assignment/takeover receipt/barrier/term-2 lease history 与 `commit_permits.permit_state` CAS 弄脏全部回滚——takeover 六表无幻影行、lease history 恰好 2 行、assignment 1 行 Active、registry 保持 `FrozenForPermit`、`control_epoch` 不动，重做 fence 成功且重放不二次推进。
- F2 commit 后崩溃：完整 takeover 链（fence receipt + exact roots + member manifest + assignment `TakeoverPending` + pending takeover receipt + v35 barrier observation）逐位保留，fence/barrier 重放返回原结果、observation 不重复。
- F3/F4 IoErr 与 ENOSPC：fence 与 barrier 事务均 typed fail-closed（错误链含 i/o/full）、无半截状态（registry 不冻结、assignment 保持 Active、`control_epoch` 不动），disarm 后同一操作成功。
- F5 静默丢写/撕裂尾部：`PowerLossAfter` 幻影 barrier 重开不可见且重做确定性 receipt id 一致；WAL 截断隐藏整个 fence 事务（registry 回 `FrozenForPermit`、重做 receipt id 一致、`control_epoch` 恰好 +1）或只隐藏 barrier 事务（fence 前缀完整、重做 receipt id 逐位一致）。
- F6 故障解除后：同一 authority 实例从已提交前缀继续，fence + barrier 完整收口、coverage `LocallyCovered`，完整重开可恢复。
- 第二轮增量（v28/v29 lease-binding 写路径，`lease_binding_fault_injection.rs` 7 测试）：lease-bound permit 签发（v28 binding 列 + v31 assignment + registry freeze 同事务）与 lease-bound finalize 在 IoErr 下 typed fail-closed 无半截状态；lease-bound adoption（v29 binding 列 + sequence 推进同事务）在 ENOSPC 下 typed fail-closed 无半截状态；kill-9 中断 mid-tx 幻影 v29 receipt（带 binding 列）与 permit CAS 弄脏全部回滚；commit 后崩溃 lease-bound adoption 逐位保留、重放不重复、v29 binding 列 UPDATE 被 immutable trigger 拒绝；PowerLossAfter 幻影 finalize 重开不可见且重做确定性 receipt id 一致；WAL 撕裂尾部隐藏 finalize 事务且重做收敛。
- takeover 与 lease-binding 两个矩阵文件均已通过三平台 CI（run 31962738904 / 31963113968）。
- 详见 [B-TASK-008C2G-FAULT](../evidence/stage-b/b-task-008c2g-takeover-fault-matrix.md)；限制：kill-9 ≠ 真实断电、macOS 本地、F4 全集（checkpoint/backup/migration 变体）未覆盖、真实 ENOSPC 探针未运行。

### 4.86 Reservation finalize/refund 双重记账结算（B-RESOURCE-005）

- schema v5 为既有 Reservation 增加 `finalize_receipt_id`/`finalized_at_ms` overlay 列（不触碰 v1 `state` CHECK），新增 immutable `reservation_finalize_receipts` 表、唯一索引、binding insert/update 触发器与 overlay-binding immutable 触发器；v1–v4→v5 幂等迁移，partial schema fail-closed。
- `finalize_reservation` 只接受 ACTIVE + 当前 Driver fence 的 Reservation，逐位校验 operation/activation 绑定、时间戳单调与 final usage 的 high-water/upper-bound 约束；同一事务内写入 immutable `FinalizationReceipt`（`refund_credit = upper_bound - final_usage`）、置 `FINALIZED` overlay、并把 refund 记回账户 `available_credit`（双重记账 hold 原子释放）。
- 结算后迟到 `consume`/`quarantine` 显式 `ReservationFinalized`；精确重放逐字节返回原 Receipt，异 proof/usage `IdempotencyConflict`；overlay 绑定一旦设置不可改写/清空；no-effect 结算（final_usage=0）全额退还 hold；重启后逐位回读同一 Receipt。
- 新增只读 `inspect_reservation`（全字段含 terminal overlay）与 `inspect_finalize_receipt`（owner 回读 + 逐位核对）；既有 reserve/activate/consume/quarantine 与 v1–v4 migration 语义保持（15 项 resource 测试全过）。
- 增量：QUARANTINED→FINALIZED reconciliation 解冻——caller 随后提供 effect-closed proof 时，校验 quarantine receipt 与 reservation 的绑定后同一事务清除 QUARANTINED overlay 指针、写 FINALIZED overlay/receipt 并退款（冻结 high-water 为基线）；immutable quarantine receipt 行保留为审计证据（`inspect_quarantine_receipt` 在解冻后返回 `CorruptRecord`，文档化）。
- 增量（故障矩阵）：`nlos-resource` 新增 `open_with_vfs` 并接入 `nlos-store-fault`，finalize 表组对齐 F1–F4 矩阵（kill-9 中断/commit 后崩溃/IoErr/ENOSPC/静默丢写与撕裂尾部/解除后继续，7 测试）；authority 代码零改动。
- 详见 [B-RESOURCE-005](../evidence/stage-b/b-resource-005-finalize-refund.md)；限制：proof digest 为 caller-asserted opaque 摘要、无 endpoint 签名、risk/rebate ledger、late rebate、多维资源与跨 authority resource/cost receipt 及 TaskCommitReceipt resource consumption 接线仍未实现；三平台 CI 已随 run 32099012698 通过。

### 4.87 Takeover barrier observation principal 签名验证（B-TASK-008C2G-BARRIER-SIG）

- `nlos-identity` `KeyPurpose` 新增 `BarrierObservationSigning = 2`（encode/decode 接受 {1,2}，schema CHECK 放宽为 `purpose IN (1,2)`，存量行全为 1 不受影响）；新增 `verify_barrier_observation_signature`，八步验证链（binding/purpose/revocation/validity/InvalidPublicKey/`verify_strict`）与 `verify_semantic_authority_signature` 逐位对齐，零新增错误变体；proof 类型沿私有字段 + const getter 模式。
- `nlos-task` schema v36 为 `task_authority_takeover_barrier_receipts` 增加五个可空 signer 列（principal/control domain/key 各 16B、key generation INTEGER>=1、signature 64B，各带 NULL/长度 CHECK），`signer_coupled` BEFORE INSERT 触发器强制五列同现同缺；v35→v36 幂等迁移，partial schema fail-closed，golden 旧行回读 signer=None 不伪造身份事实。
- 新公开 API `record_authority_takeover_barrier_receipt_signed`：单 `BEGIN IMMEDIATE` 事务内先跑与 unsigned 路径共享的观察核心校验（takeover Pending、exact_fence_set_root、FrozenForTakeover binding、manifest membership + root 复算），再对 `barrier_observation_signature_message`（domain `llmos/takeover-barrier-observation/v1`，覆盖 takeover/participant/remote_receipt/barrier_digest/服务端权威 fence_set_root）做 identity 验签，失败整体回滚零写入；signer 列取 verified proof 值而非 caller 自报；unsigned→signed 或异签名重放 `CorruptRecord` fail-closed；unsigned 路径行为逐位不变。
- coverage 判定、parent takeover receipt 状态、successor assignment 激活语义均不变；跨进程 IPC transport、防重放窗口与真实远端 barrier 语义验证仍是后续切片。增量（同日）：签名写路径 F1–F6 故障注入矩阵（`barrier_signature_fault_injection.rs`，7 测试：kill-9 中断/commit 后崩溃/IoErr/ENOSPC/静默丢写与撕裂尾部/解除后继续，全程公开 signed API、identity DB 保持健康、receipt id 经测试内独立 SHA-256 镜像派生锚定）与 term-3 反重放不可构造性验证（冻结 registry 上 term-3 fence 被 `AuthorityLeaseBindingMismatch` 结构性拒绝，跨 takeover 重放无目标）。详见 [B-TASK-008C2G-BARRIER-SIG](../evidence/stage-b/b-task-008c2g-barrier-principal-signature.md) §5；限制：macOS 本地、真实断电/ENOSPC 探针未运行、跨进程 transport 与 cross-term adoption 仍未实现。

### 4.88 TakeoverControl 跨进程签名 barrier 提交（B-TASK-008C2G-IPC）

- 新 `nlos.sabi.TakeoverControl` v1.0：5 消息 payload 家族（Target/Evidence/Signature/Record + Submit request）+ 64 KiB bound + registry 第 5 schema；TS/Python 生成物 check-in（既有生成物零漂移），buf lint/format/typecheck 通过。
- 新 crate `nlos-takeover-control`：零状态 handler（`&SqliteTaskAuthority + &IdentityAuthority + TakeoverControlAuthorizer` 插件），单一 MUTATION `submit_barrier_observation`（SABI context 强制 idempotency key）委托既有 store 验签路径；响应 signer 字段全部取自 verified proof。
- 信任模型：caller 与签名 issuer 显式解耦（capability 授权 caller；identity authority 验证远端 participant 签名）——与 SystemControl `caller==issuer` 的差异有 crate 文档说明。
- 错误映射表 `to_sabi_failure`（偿还 006L 明示之债）：identity proof 失败→RIGHTS、replay 冲突（含 unsigned/signed 混写）→CONFLICT、takeover 状态→STATE、NOT_FOUND/INVALID_ARGUMENT/DURABILITY(+幂等重试指引)/DRIVER/NOT_SUPPORTED；失败以保留 request_id/correlation 的合法 SabiFailure 信封跨 IPC 返回。
- 后续 typed adapter 增量新增 `TakeoverControl::handle_for_ipc`；普通 duplex helper 与真实 Unix socket 拒绝 caller 已统一使用 failure envelope，未知 method 保留 context 并返回 `NOT_SUPPORTED + DO_NOT_RETRY`。feature-gated conformance server 为 crash-hook 的 `should_hold` outcome 保留 `handle` 的 `Result` 分支，未声称全量 caller 零手工包装。
- 测试 6 项：duplex happy path（IPC 级幂等 replay 逐字节一致 + coverage LocallyCovered）、真实 Unix socket + SnapshotDirectory negotiate + ExactPeerAuthorizer 真实 peer 门控、RIGHTS×2、CONFLICT、NOT_SUPPORTED。
- 详见 [B-TASK-008C2G-IPC](../evidence/stage-b/b-task-008c2g-takeover-control-ipc.md)；增量已补上 feature-gated TypeScript/Python payload conformance 与 Windows named-pipe handler round-trip，三平台 + MSRV run 32192662820 已过；限制还包括无时间窗防重放（trusted clock 独立 authority）、ExactPeerAuthorizer 为 OS 凭证非 principal attestation、CorruptRecord 串映射与 store 静态消息结构耦合、并发竞争与 IPC 层崩溃注入。

### 4.89 Successor term registry 重开与新 permit 接线（B-TASK-008C2G-SUCCESSOR-REGISTRY）

- `reopen_successor_registry` 只接受已 `Complete` 的 takeover receipt、逐位匹配的 successor lease 和已激活 successor assignment；同一 `BEGIN IMMEDIATE` 内复制 frozen participant tuple 到 `generation + 1` 的 `Open` registry（`prior_root` 链）、旧 successor assignment `Active→Fenced`、新 registry-bound assignment `Active` 插入，并推进 Task `control_epoch`。
- 新 assignment ID 继续由现有 `(task, task_generation, authority, term, registry_binding)` 公式派生，避免同 term 双 Active；既有 lease-bound `CommitPermit` path 在新 generation 上签发，冻结后 registry 进入 `FrozenForPermit`。
- 重开 replay 读取 registry creation receipt、旧/新 assignment 与 root 链，允许后续 permit 将 registry 变为 `FrozenForPermit` 仍返回同一 identity projection；completion replay 对 rotation 后旧 successor assignment 的合法 `Fenced` 形态保持逐位稳定。
- 详见 [B-TASK-008C2G-SUCCESSOR-REGISTRY](../evidence/stage-b/b-task-008c2g-successor-registry.md)；截至该段历史检查点，限制为只复制本地 participant tuple、未重新取得跨 authority endpoint proof/attestation；旧 permit 的核心 cross-term adoption 已由 [B-TASK-008C2G-CROSS-TERM-ADOPTION](../evidence/stage-b/b-task-008c2g-cross-term-adoption.md) 接通，TS/Python conformance 与 Windows named pipe round-trip 已由后续 4.91 接入，Artifact/Semantic high-level 跨 term 与 rotation 专属 VFS 故障矩阵仍未完成。


### 4.90 旧 quarantined permit 的 successor-term adoption（B-TASK-008C2G-CROSS-TERM-ADOPTION）

- schema v38 新增独立 immutable `task_cross_term_adoption_receipts`，不改写旧
  same-term adoption 表；表以 takeover receipt、successor assignment、original/current
  lease/registry、current control/cancel epoch 和 exact fenced participant root 形成
  可审计证明链，并以唯一 idempotency key、FK 和 no-delete/update trigger 固化。
- `adopt_permit_across_takeover` 只接受已 quarantine 的旧 permit、`Complete` takeover、
  exact fence root、`generation + 1` successor registry、Active successor assignment
  和仍 live 的 successor lease；同一事务推进 adoption/control epoch，跨 proof 或 stale
  cancel/assignment/registry fail closed。
- EffectUnknown reconcile、pre-effect close 与 v3 finalize 在 cross-term receipt 下
  使用 successor registry binding；replay 先读 durable receipt，避免重复 mutation；
  adoption scope 仍禁止新 EffectPermit、dispatch、participant registration 和 proposal
  change。
- 新 [B-TASK-008C2G-CROSS-TERM-ADOPTION](../evidence/stage-b/b-task-008c2g-cross-term-adoption.md)
  通过真实 Semantic participant/write-set、signed barrier、takeover completion、
  registry reopen、successor reconcile/finalize 与 SQLite restart readback；`nlos-task`
  全套测试、clippy 与 fmt 已通过。
- 仍为 `PARTIAL_PASS`：本地核心 Effect 路径已接通，但 Artifact/Semantic high-level
  跨 term、远端 cleanup/endpoint attestation、并发/崩溃及 rotation 专属故障矩阵仍未完成；
  TS/Python conformance 与 Windows named-pipe handler round-trip 已由 4.91 独立接入，
  三平台 + MSRV run [32192662820](https://github.com/cty12356541/llmos/actions/runs/32192662820) 已通过。

### 4.91 TakeoverControl 跨语言 conformance 与 named-pipe handler round-trip（B-TASK-008C2G-IPC-CONFORMANCE）

- `nlos-takeover-control` 新增 `conformance-server` feature 和
  `takeover-control-conformance` binary：启动 deterministic pending takeover fixture，
  输出 bounded manifest，使用既有 `TakeoverControl::handle` 服务两次 one-request
  连接；第二次必须得到相同 durable observation，退出前检查 durable row 恰为 1、
  coverage 为 `LocallyCovered`。
- `tests/conformance/ipc/takeover_control.ts` 与 `.py` 均从 manifest 构造
  `SubmitBarrierObservationRequest`，按 common SABI MUTATION context 携带 caller、
  capability、deadline、correlation 和 idempotency key，校验 verified signer、Receipt
  response、record fields 与第二连接的 byte-equal replay。
- 本地 macOS 已通过 `npm run schema:lint`、`schema:check-generated`、`schema:typecheck`、
  两语言现有 IPC/directory conformance、新 TakeoverControl 两语言 conformance、
  `cargo test -p nlos-takeover-control --features conformance-server`、feature clippy
  与 fmt；workflow 已把两条新命令接入 Ubuntu/macOS/Windows job。三平台 + MSRV
  run [32192662820](https://github.com/cty12356541/llmos/actions/runs/32192662820) 已通过，
  Pages run [32192662841](https://github.com/cty12356541/llmos/actions/runs/32192662841) 成功。
- 当前状态为 `PARTIAL_PASS`：受控 kill-after-commit/restart 与 8 连接真实端点压力已有本地证据；长时/高数量
  连接 soak、真实断电/WAL 撕裂尾部、随机/信号级崩溃矩阵、真实 Capability authority、
  principal-level peer attestation 和 npm/PyPI 长期 SDK packaging 仍是明确
  后续项。

### 4.92 TakeoverControl 多 caller 并发线性化（B-TASK-008C2G-IPC-CONCURRENCY）

- `concurrent_callers_linearize_to_one_verified_observation` 使用多线程 Tokio，启动两个
  独立 duplex IPC server/client 对；两个 caller 使用不同 request/caller identity，但提交
  同一 signed observation。共享 `SqliteTaskAuthority` 的 `BEGIN IMMEDIATE` 单写边界将竞争
  串行化，两个响应 payload 的 verified `BarrierObservationRecord` 逐位相同。
- 断言 durable barrier row 恰为 1、返回 signer proof 保持 verified、coverage 仍为
  `LocallyCovered`，并确认两个 transport response 的 request ID 仍分别属于各自 caller。
- 本地 `cargo test -p nlos-takeover-control --quiet`（7 项）、workspace 445 项、feature
  clippy/fmt 已通过；当前状态 `PARTIAL_PASS`，第九增量三平台 + MSRV run 32194086430
  已通过。该证据只覆盖
  duplex handler 并发，不外推为真实 Unix/named-pipe 多连接压力、crash/fault matrix 或
  Capability/Principal attestation。

### 4.93 TakeoverControl IPC 故障映射与同 key 恢复（B-TASK-008C2G-IPC-FAULT-MAPPING）

- `run_ipc_write_fault` 在实际 `TakeoverControl::handle` duplex IPC 路径上注册 fault VFS，分别用 `FailWritesAfter { remaining: 0, code: IoErr }` 与 `... code: Full` 注入首个持久化写失败；两场景均验证 response 为合法 mutation failure，`SabiErrorCode::Durability` 搭配 `RetryDirective::RetrySameIdempotencyKey`，并确认 durable barrier receipt 为空。
- 解除 fault 后不改 request/idempotency key 重试，响应恢复为已验签 `BarrierObservationRecord`；durable receipt 恰为 1，signer proof 保持存在，coverage 为 `LocallyCovered`。测试以进程内异步锁序列化全局 fault VFS，panic/drop 时自动 disarm，避免污染其他测试。
- 本地 `cargo test -p nlos-takeover-control --features conformance-server` 9 项、`cargo test --workspace --quiet` 447 项（另 2 项既有 scale probe ignored）、feature clippy/fmt 与 diff 检查已通过；三平台 + MSRV run [32196354141](https://github.com/cty12356541/llmos/actions/runs/32196354141)、Schema fuzz smoke run [32196354132](https://github.com/cty12356541/llmos/actions/runs/32196354132)、Pages run [32196354259](https://github.com/cty12356541/llmos/actions/runs/32196354259) 均成功。该证据不外推为进程崩溃、真实断电、WAL 撕裂尾部或真实 Unix/named-pipe 多连接压力。

### 4.94 TakeoverControl IPC 静默丢写恢复（B-TASK-008C2G-IPC-POWERLOSS）

- `ipc_power_loss_write_loss_is_invisible_and_same_key_recovers` 在实际 `TakeoverControl::handle` duplex IPC 路径上注册 fault VFS，使用 `PowerLossAfter { remaining: 0 }` 让首个写入及其 sync/truncate 静默丢弃；handler 仍返回完整 signed record，模拟“调用方看到成功但进程随后消失”的窗口。
- 关闭原 authority 并以同一 VFS 重开后，phantom barrier row 不可见、coverage 回到 `Partial`；不修改 request/idempotency key 重做，恢复为单行 signed record，signer proof 保持存在，coverage 为 `LocallyCovered`。
- 本地 `cargo test -p nlos-takeover-control --features conformance-server` 10 项、`cargo test --workspace --quiet` 448 项（另 2 项既有 scale probe ignored）、feature clippy/fmt 与 diff 检查已通过；三平台 + MSRV run [32197845869](https://github.com/cty12356541/llmos/actions/runs/32197845869) 与 Pages run [32197845859](https://github.com/cty12356541/llmos/actions/runs/32197845859) 均成功。该模型不外推为真实进程 kill、断电或 WAL 撕裂尾部恢复。

### 4.95 TakeoverControl 提交后进程崩溃/重启恢复（B-TASK-008C2G-IPC-CRASH-RESTART）

- `takeover-control-conformance` 增加测试专用环境变量 `NLOS_TAKEOVER_CONTROL_HOLD_AFTER_COMMIT`。当实际 `TakeoverControl::handle` 成功返回、持久化事务已经完成后，server 输出 `COMMIT_READY` 并暂停在响应发送前；该钩子只在 feature-gated conformance binary 生效。
- TypeScript 与 Python 客户端均启动 hold server，发起同一 mutation request，等待 `COMMIT_READY` 后 kill server，并断言 in-flight exchange 只得到 IPC 断连错误而没有成功响应。随后以同一 authority/identity 路径启动第二个 server，重送完全相同的 request/idempotency key，校验 verified signed record、单 durable row/`LocallyCovered`，并用第二连接逐字节 replay。
- 本地 `cargo test -p nlos-takeover-control --features conformance-server` 10 项、workspace 448 项、schema lint/generation/typecheck、既有 TS/Python IPC/directory conformance、两语言 TakeoverControl conformance、feature clippy/fmt 与 diff 均通过；三平台 + MSRV run [32229735359](https://github.com/cty12356541/llmos/actions/runs/32229735359) 与 Pages run [32229735358](https://github.com/cty12356541/llmos/actions/runs/32229735358) 均成功。该证据是受控 process kill/restart 窗口，不外推为随机崩溃、真实断电或 WAL 撕裂尾部恢复。

### 4.96 TakeoverControl 真实 Unix/named-pipe 多连接压力（B-TASK-008C2G-IPC-MULTI-CONNECTION）

- `takeover-control-conformance` 新增 `NLOS_TAKEOVER_CONTROL_CONNECTIONS` 配置，服务端将连接数限制在 2–32；Unix listener 与 Windows `NamedPipeListenerAdapter` 均先建立下一实例，再并发 spawn 每个 one-request handler，所有 handler 共享同一 `SqliteTaskAuthority` writer。
- TypeScript/Python 各启动 8 连接 server，同时提交 8 个不同 request/correlation/caller identity、同一 idempotency key 的 mutation request。不同 caller 的 response envelope 仍保留各自 request context；解码后的 durable `BarrierObservationRecord` 逐字节一致，server 退出前确认 durable row 恰为 1、coverage 为 `LocallyCovered`。
- 本地 `cargo test -p nlos-takeover-control --features conformance-server` 10 项、workspace 448 项、schema lint/generation/typecheck、既有 TS/Python IPC/directory conformance、两语言 TakeoverControl conformance、feature clippy/fmt 与 diff 均通过；远端三平台 + MSRV 运行待本增量提交后回填。该证据覆盖 8 连接受控压力，不外推为长时/高数量 soak、随机崩溃、真实断电或 WAL 撕裂尾部恢复。

### 4.97 TakeoverControl IPC WAL 撕裂尾部恢复（B-TASK-008C2G-IPC-WAL-TAIL）

- `takeover-control-conformance` 增加测试专用 `NLOS_TAKEOVER_CONTROL_TRUNCATE_WAL_AFTER_COMMIT`：在真实 `TakeoverControl::handle` 完成 durable commit 后，将最后一个 SQLite WAL commit frame 截断到中段并输出 `WAL_TORN_READY`，随后保持进程挂起，避免把 transport 断连误判为提交成功。
- TypeScript/Python 各启动该 server，发起同一 mutation，等待 `COMMIT_READY`/`WAL_TORN_READY` 后 kill 进程并断言 in-flight IPC 失败；移除 `-shm` 索引后，以同一 authority/identity 路径重启，确认 SQLite 恢复丢弃不完整尾部；同一 request/idempotency key 重做得到已验签、单行 `LocallyCovered` record，第二连接 replay 逐字节一致。
- 本地 `cargo fmt --all -- --check`、conformance server 编译、schema typecheck、两语言 TakeoverControl conformance（含 TS/Python WAL 场景）与 Python 编译检查已通过；三平台 + MSRV run [32374724436](https://github.com/cty12356541/llmos/actions/runs/32374724436) 和 Pages run [32374724524](https://github.com/cty12356541/llmos/actions/runs/32374724524) 均成功。该证据是可重复的 test-only WAL frame 撕裂模型，不外推为真实断电、随机信号崩溃、长时/高数量连接 soak、时间窗 anti-replay 或真实 Capability/principal attestation。

### 4.98 TakeoverControl 32 连接 × 4 轮 bounded soak（B-TASK-008C2G-IPC-HIGH-CONNECTION-SOAK）

- `takeover-control-conformance` 增加测试专用 `NLOS_TAKEOVER_CONTROL_ROUNDS`（1–8），每轮接收 `NLOS_TAKEOVER_CONTROL_CONNECTIONS` 个真实连接后并发 join handler；Unix socket 与 Windows named pipe 共用同一批次逻辑，最终统一检查单 durable row 与 `LocallyCovered`。
- TypeScript/Python 各配置 32 个连接、4 轮；每轮先建立并保持 32 个真实端点连接 100ms，再提交 32 个不同 request/correlation/caller identity、共享同一 idempotency key 的 mutation。连续 4 轮共 128 个会话，所有 response context 与 verified durable record 逐字节一致，server 正常退出。
- 本地 conformance server 编译、Rust feature 10 项、workspace 448 项（另 2 项既有 scale probe ignored）、schema typecheck、TS/Python conformance、Clippy/fmt 已通过；三平台 + MSRV run [32400691280](https://github.com/cty12356541/llmos/actions/runs/32400691280) 和 Pages run [32400691270](https://github.com/cty12356541/llmos/actions/runs/32400691270) 均成功。该证据是 bounded high-connection soak，不外推为分钟级/长时运行、真实断电、随机信号崩溃矩阵、时间窗 anti-replay 或真实 Capability/principal attestation。

### 4.99 TakeoverControl 提交前/后 × SIGTERM/SIGKILL 信号级崩溃矩阵（B-TASK-008C2G-IPC-SIGNAL-CRASH-MATRIX）

- `takeover-control-conformance` 新增测试专用 `NLOS_TAKEOVER_CONTROL_HOLD_BEFORE_COMMIT`：在真实 `TakeoverControl::handle` 进入 durable commit 前发出 `PRE_COMMIT_READY` 并保持进程存活；该钩子与既有 `NLOS_TAKEOVER_CONTROL_HOLD_AFTER_COMMIT`（提交后 `COMMIT_READY`）并入同一 test-only 崩溃注入模型（CrashInjection），fixture/暂停/截断/多轮钩子均不进入生产 daemon。提交 `3a4a73db056523ad37222903a99d654ec3843827`。
- TypeScript/Python 镜像跑四格矩阵：pre-term/pre-force（`PRE_COMMIT_READY`）与 post-term/post-force（`COMMIT_READY`）暂停点 × SIGTERM/SIGKILL。每格客户端在 stdout 观察到 marker 后向服务进程发送对应信号并断言 in-flight IPC 失败；随后以同一 authority/identity 路径与同一 request/idempotency key 重启——pre-commit 格重做提交、post-commit 格直接恢复——均收敛为单行已验签 `LocallyCovered` durable record，第二连接 replay 逐字节一致（TS `toBinary` deepEqual / Python `SerializeToString` 比对）。
- 本地 macOS 门：`cargo test --workspace --quiet` 448 通过/2 既有 ignored、workspace clippy `-D warnings` 与 fmt、`npm run schema:lint`/`schema:check-generated`/`schema:typecheck`、TS 与 Python TakeoverControl conformance（含信号矩阵）全部 exit 0（commit `3a4a73db056523ad37222903a99d654ec3843827`）。三平台 + MSRV run [32448381893](https://github.com/cty12356541/llmos/actions/runs/32448381893)（Windows/Ubuntu/macOS/MSRV job 全部成功；scale probe 为 schedule-only 设计内跳过）和 Pages run [32448381900](https://github.com/cty12356541/llmos/actions/runs/32448381900) 均成功；schema fuzz smoke 按路径过滤对本 commit 不适用。该证据是确定性暂停点上的信号级崩溃矩阵，不外推为随机时刻进程崩溃、分钟级/长时运行 soak、真实断电、时间窗 anti-replay 或真实 Capability/principal attestation。

### 4.100 TakeoverControl 固定 seed 随机延迟崩溃矩阵（B-TASK-008C2G-IPC-RANDOM-CRASH-MATRIX）

- `takeover-control-conformance` 新增 `NLOS_TAKEOVER_CONTROL_RANDOM_CRASH_PHASE`（`before`/`after`）与 `NLOS_TAKEOVER_CONTROL_RANDOM_CRASH_SEED`；服务端以固定 64-bit wrapping 公式派生 40–160ms 延迟并输出 `RANDOM_CRASH_READY`，客户端在首三分之一延迟处终止。该 PRNG、延迟和钩子均为 feature-gated 测试设施，不模拟真实随机外部断电。
- TypeScript/Python 各覆盖提交前/后 3 个固定 seed（共 6 格），Unix 按场景使用 SIGTERM/SIGKILL，Windows force 场景退化为平台可用的终止调用；每格以同一 authority/identity、同一 request/idempotency key 重启，验证单行 signed/`LocallyCovered` 与逐字节 replay。默认短 conformance 及本矩阵均通过。
- 本地 `cargo fmt --all -- --check`、conformance server check/clippy、`cargo test -p nlos-takeover-control --features conformance-server --quiet`（10 项）、`npm run schema:typecheck`、`npm run takeover-control:test:typescript`、Python conformance 与 `git diff --check` 均通过；三平台 + MSRV run [32562950737](https://github.com/cty12356541/llmos/actions/runs/32562950737) 与 Pages run [32562950732](https://github.com/cty12356541/llmos/actions/runs/32562950732) 均成功（head `6aca122`）。该证据不外推为真实随机时刻 kill、真实断电、时间窗 anti-replay 或真实 Capability/principal attestation。

### 4.101 TakeoverControl 分钟级长时 IPC soak（B-TASK-008C2G-IPC-LONG-SOAK）

- 新增独立 `tests/conformance/ipc/takeover_control_long_soak.ts`、`.py` 与 `takeover-control:long-soak:typescript` npm 入口；默认参数为目标压力 60 秒、8 轮、32 个真实 Unix/named-pipe 连接。为避免服务端 bounded read timeout，单轮连接保持上限 1 秒，再以 fresh fixture session 累积压力；server 的最终检查仍要求 durable row=1、coverage=`LocallyCovered`。
- TypeScript 默认：`LONG_SOAK duration_ms=60000 elapsed_ms=76750 pressure_ms=64000 rounds=8 connections=32 sessions=8 calls=2048 durable_rows=1 coverage=LocallyCovered`；Python 默认：`LONG_SOAK duration_ms=60000 elapsed_ms=76965 pressure_ms=64000 rounds=8 connections=32 sessions=8 calls=2048 durable_rows=1 coverage=LocallyCovered`。每个 response 的 request/correlation context、原始 protobuf payload、signer/receipt 字段均经验证，短回归（2 秒、2 轮、8 连接）亦通过。
- 手动三平台 workflow run [32570025502](https://github.com/cty12356541/llmos/actions/runs/32570025502) 的 Ubuntu/Windows/macOS 全部成功执行 TS/Python 60 秒入口；常规三平台 + MSRV run [32564230619](https://github.com/cty12356541/llmos/actions/runs/32564230619) 与 Pages run [32564230617](https://github.com/cty12356541/llmos/actions/runs/32564230617) 亦成功。该证据覆盖三平台分钟级 transport 压力，不外推为真实断电、随机外部时刻崩溃、时间窗 anti-replay 或真实 Capability/principal attestation。

### 4.102 TakeoverControl 外部 supervisor 时序终止（B-TASK-008C2G-IPC-EXTERNAL-TIMING-KILL）

- 新增独立 TypeScript/Python 入口；客户端清除 `HOLD_*`、`RANDOM_CRASH_*`、WAL 与连接数环境变量，不设置 server crash hook。请求发出后用 OS CSPRNG 采样 0–64ms 延迟，直接以 SIGTERM/SIGKILL（Windows 为 TerminateProcess 等价路径）终止 server，再以同一 authority/identity 与 idempotency key 重启。
- 本地 macOS TS/Python 各 8 trials 均恢复为单行 signed/`LocallyCovered` record，第二次 replay 逐字节一致；三平台手动 workflow [32584668341](https://github.com/cty12356541/llmos/actions/runs/32584668341)、常规 Rust + MSRV CI [32584611547](https://github.com/cty12356541/llmos/actions/runs/32584611547) 与 Pages [32584611605](https://github.com/cty12356541/llmos/actions/runs/32584611605) 均成功。该门仍不定位 commit phase，也不等同真实断电。

### 4.103 Semantic publication coordinator 故障前缀/重启矩阵（B-TASK-008C2G-COORD-SEM-FAULT-1）

- `SemanticAuthority::open_with_vfs` 仅为测试故障注入选择 named SQLite VFS；新增 9 项 coordinator 测试覆盖 owner `IOERR`/`ENOSPC`、`PowerLossAfter`、WAL 撕裂尾部、Task consumer 写失败及 READY 后终态 finalize 写失败。
- 各场景均从 durable prefix 重启：无 publication/head 幻影，owner receipt 保持单行，Task terminal finalize 只产生一次 `TaskCommitReceipt`。该门只证明本地 SQLite 故障前缀，不外推真实硬件掉电、跨机器原子提交或 Principal peer attestation。

### 4.104 Semantic pending restart scan（B-TASK-008C2G-COORD-SEM-RESTART-SCAN）

- `semantic_pending_restart_scan.rs` 在 owner publication durable、TaskAuthority 被丢弃并重开后调用公开 `converge_pending(1, 9)`；coordinator 从持久化 plan/expectation 读取，不接受 caller 注入 event/target/receipt，完成 owner exact replay、单条 `SemanticTaskCommitReceipt` 消费与 `FINALIZED` 收敛。
- 目标测试二进制包含既有 4 项 semantic convergence baseline 与 1 项 restart-scan 测试，共 5 项通过；targeted Clippy、fmt、diff check 通过。该证据只覆盖本地 SQLite 两 authority bounded recovery，不外推跨机器原子提交、真实硬件掉电、Principal attestation 或完整 TaskWriteSet。

### 4.105 TakeoverControl `handle_for_ipc` typed adapter（B-TASK-008C2G-IPC-TYPED-ADAPTER）

- `TakeoverControl::handle_for_ipc` 将 handler 错误统一转换为 typed failure envelope；普通 duplex helper 与真实 Unix socket 拒绝 caller 已迁移，未知 method 保留 request context 并返回 `NOT_SUPPORTED + DO_NOT_RETRY`，payload/Operation/Receipt 为空。
- feature-gated conformance server 仍使用 `handle` 的 `Result`，因为 crash-hook 需要成功提交结果来设置 `should_hold`；这是测试 outcome 边界，不声称所有手工包装均已消除。本地 TakeoverControl 10 项、feature check/clippy/fmt 通过；本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。

### 4.106 Recovery metrics snapshot/error matrix（B-TASK-006M-METRICS-SNAPSHOT）

- `FlappingHealth` 以 generation 计数证明单次 `export_metrics` 只读取一次 health snapshot；live TaskAuthority durable gauges 仍覆盖 worker cache。
- lifecycle/counter/gauge sink failure matrix 在首个失败样本停止并返回 typed backend error，后续 sink 不再调用；metrics 专属测试共 3 项（本轮新增 2），本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。

### 4.107 SystemControl recovery metrics cross-language golden（B-SCHEMA-014-METRICS-GOLDEN）

- `ArtifactRecoveryOperationsSnapshot` 固定 deterministic protobuf bytes 由 Python `SerializeToString(deterministic=True)` 与 TypeScript `toBinary` 共同验证；覆盖 optional retry delay/alert ack、lifecycle enum、last-failure authority/id 与 alerts 截断，清除 retry delay 后 bytes 必须改变。
- 该项只补强 schema/encoding conformance，不外推 concrete metrics exporter；本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功。

### 4.108 Mixed Effect + Semantic pending restart convergence（B-TASK-008C2G-COORD-SEM-MIXED-RESTART）

- `semantic_pending_mixed_restart_scan.rs` 先持久化 mixed Effect + Semantic finalize envelope，完成 Semantic owner publication 与 optional Effect close，再丢弃/重开 TaskAuthority。
- 仅调用公开 `converge_pending(1, 11)` 即恢复单条 Semantic publication、单条 TaskCommitReceipt、`FINALIZED` 与空 incomplete scan；目标测试二进制 5 项、targeted Clippy/fmt/diff 通过；本批 Rust cross-platform/MSRV CI [32624822987](https://github.com/cty12356541/llmos/actions/runs/32624822987) 与 Pages [32624822965](https://github.com/cty12356541/llmos/actions/runs/32624822965) 均成功，仍是单机 bounded evidence。

### 4.109 Mixed Effect + Semantic fault-prefix/restart matrix（B-TASK-008C2G-COORD-SEM-MIXED-FAULT）

- `semantic_mixed_convergence_fault_injection.rs` 在同一 mixed Effect + Semantic sealed write set 上覆盖三个 durable boundary：Semantic owner publication 写失败后重开、owner receipt 已 durable 但 Task consumer 写失败后重开、READY 后 mixed terminal finalize 写失败后重开；每个场景均通过公开 `converge_pending` 从 durable prefix 收敛。
- 目标测试二进制共 7 项（4 项既有 Semantic convergence baseline + 3 项 mixed fault tests）；本地 targeted tests、Clippy、fmt/diff 与 workspace 均通过。Rust cross-platform/MSRV CI [32627556597](https://github.com/cty12356541/llmos/actions/runs/32627556597) 与 Pages [32627556621](https://github.com/cty12356541/llmos/actions/runs/32627556621) 均成功。
- 证据边界仍为测试专用 SQLite/VFS `IOERR`/`FULL` fault-prefix；不外推真实硬件掉电、跨机器原子提交、外部 provider proof/attestation、Trust View/vector checkpoint 或完整 TaskWriteSet。

### 4.110 Artifact publication pending restart scan（B-TASK-008C2G-COORD-ARTIFACT-RESTART-SCAN）

- `artifact_pending_restart_scan.rs` 先在同一 Artifact publication plan 中持久化两个 Artifact owner publication receipts，确认 TaskAuthority 仍为 `PUBLISHING` 且本地 publication consumer 为空；随后丢弃并重开 TaskAuthority/ArtifactAuthority。
- 仅调用公开 `ArtifactCommitCoordinator::converge_pending(1, 6_000)` 即消费两条原始 owner receipt，返回一条嵌套 TaskCommitReceipt，两个 Artifact head 到 revision 1，plan 为 `FINALIZED`；后续 `converge` 为逐位相同 replay，空 pending scan 保持不变。目标二进制 1 项、targeted Clippy/fmt/diff 与 workspace 均通过；Rust cross-platform/MSRV CI [32627556597](https://github.com/cty12356541/llmos/actions/runs/32627556597) 与 Pages [32627556621](https://github.com/cty12356541/llmos/actions/runs/32627556621) 均成功。
- 增量 `artifact_multi_record_fault_restart.rs` 在第一条 receipt 已消费、第二条 owner publication 已 durable 但 nested receipt 写失败的前缀上重开两 authority；移除故障后仅调用 `converge_pending(8, 5_300)` 补齐缺失 receipt，仍只得到一条完整 TaskCommitReceipt、两个 head=1 与 `FINALIZED`，终态 replay/空 scan 均稳定。代码基线 `a9f5afe` 的 Rust cross-platform/MSRV run [32629828391](https://github.com/cty12356541/llmos/actions/runs/32629828391) 与 Pages [32629828373](https://github.com/cty12356541/llmos/actions/runs/32629828373) 均成功。
- 该项只补强本地 Artifact publication receipt consumption 的 bounded restart evidence；不等同 Artifact/Resource/Operation/Channel 的完整接线、跨机器原子提交、真实掉电或 complete TaskWriteSet。

### 4.111 Resource activation→consume→finalize 重启前缀（B-RESOURCE-005 增量）

- `activation_consume_finalize_restart.rs` 在三个 durable boundary 后依次关闭并重开 `ResourceAuthority`：`RESERVED → ACTIVE` 后回读 activation receipt，consume sequence 1 / cumulative usage 37 后回读 high-water 与 ConsumptionReceipt，finalize 后回读 FinalizationReceipt、`FINALIZED` overlay 与退款余额 963。
- finalize exact replay 不重复退款，迟到 consume 被拒绝；targeted test、`cargo test -p nlos-resource --quiet`、Clippy/fmt/diff 均通过。代码提交 `9e57694`；最新基线 `a9f5afe` 的 Rust cross-platform/MSRV run [32629828391](https://github.com/cty12356541/llmos/actions/runs/32629828391) 与 Pages [32629828373](https://github.com/cty12356541/llmos/actions/runs/32629828373) 成功。
- 证据仍限于单机 SQLite Resource owner 的生命周期前缀，不等同 TaskCommitReceipt resource/cost 接线、跨 authority atomicity、endpoint-signed proof 或真实掉电。

### 4.112 Operation durable prepare→activate 重启边界（B-OP-FENCE-002 增量）

- `operation_prepare_activate.rs` 的 2 项测试验证 schema v4 immutable preparation/activation receipt：首次 prepare 不改变 `REGISTERED`，activate 才推进 `DISPATCHED`；callback 冲突、伪造 preparation、旧 generation 与 cancel 后 activation 均 fail closed；关闭并重开后 prepare/activate exact replay 返回原 receipt/ticket，旧 direct `dispatch` 不能绕过未激活 preparation。
- `nlos-store` 全部 targets、workspace、Clippy `-D warnings`、fmt/diff 均通过。代码提交 `f6530fc`；最新基线 `a9f5afe` 的 Rust cross-platform/MSRV run [32629828391](https://github.com/cty12356541/llmos/actions/runs/32629828391) 与 Pages [32629828373](https://github.com/cty12356541/llmos/actions/runs/32629828373) 成功。
- 该切片只证明单机 Operation owner 的 durable lifecycle prefix；跨 authority/TaskWriteSet activation、签名/租约/attestation、Channel endpoint、completion 与统一 TaskCommitReceipt 仍未实现。

## 5. 当前下一验收门

`B-TASK` 自 2026-08-04 起为唯一主线工作包（采纳议题 31/32 顺序变更）。`B-SCHEMA` 保持 `IN_PROGRESS` 完成态收尾但不再持有主线；其剩余横向项（Go/C# 探针、Namespace bootstrap authority、生产目录 watch/lease/rebind、持久 deadline queue/restart recovery、Receipt authority、双向 peer auth、Python Proactor 稳定 profile、CBOR 跨语言、长期 fuzz、actual signing）在 `B-TASK` 纵切面成立前不推动 SABI 冻结。

已完成的 B-SCHEMA 验收链（保持有效）：

```text
Protobuf envelope + Rust generation + registry + first golden       DONE
  → TypeScript / Python generation + checked-in drift check         DONE
  → Buf lint / breaking + cross-language compatibility              DONE
  → deterministic CBOR profile + canonical golden                   DONE
  → protobuf / CBOR sanitizer fuzz smoke                            DONE
  → Rust typed framing + Unix/Windows platform adapters             PARTIAL PASS
  → TS/Python transport clients                                     PARTIAL PASS
  → ServiceDirectory schema + Rust negotiation core                 PARTIAL PASS
  → TS/Python directory negotiate-and-connect                       PARTIAL PASS
  → common SABI metadata/error/safe-retry validation                PARTIAL PASS
  → durable idempotency authority                                  PARTIAL PASS
  → durable idempotency SABI reconnect integration                 PARTIAL PASS
  → deadline/cancel/uncertain state machine                        PARTIAL PASS
  → Operation query/cancel payload + async timer/worker            PARTIAL PASS
  → Go/C# generation/golden probes + one independent IPC PoC       DEFERRED（B-TASK 纵切面之后）
```

`B-TASK` 首个切片验收门（议题 31 证据门条 1–3 与条 7 的子集）：

```text
durable TaskAuthority：Task 注册、TaskSnapshot 冻结输入 digest、TaskHead revision CAS   PARTIAL PASS（本地，B-TASK-001）
  → 双 TaskAttempt 注册：独立 generation、独立取消域，均绑定同一 TaskSnapshot          PARTIAL PASS（本地，B-TASK-001）
  → CommitPermit 唯一发放：只有一个 Attempt 获得 permit 并推进 TaskHead                PARTIAL PASS（本地，B-TASK-001）
  → losing/cancelled/stale Attempt 不得推进 TaskHead、不得覆盖 winner Receipt          PARTIAL PASS（本地，B-TASK-001）
  → cancel 与 permit 竞态只有规范允许的线性化结果（cancel-first / permit-first）        PARTIAL PASS（本地，B-TASK-001）
  → authority 重启后 TaskHead/Attempt/Permit 状态可恢复，无幽灵 permit                 PARTIAL PASS（本地，B-TASK-001）
```

六条均经本地 macOS/arm64 复验 + 双线程竞态 + 三平台 CI（run 30905979180）验证；`nlos-store-fault` 故障注入接入后才考虑晋升。

`B-TASK` 第二个切片验收门（议题 31 证据门条 4 与条 7 的 permit 维度，B-TASK-002）：

```text
planned slot 集承诺 + LogicalEffectId 确定性公式（descriptor 无禁止字段）            PARTIAL PASS 候选（本地，13 测试）
  → 只有 CommitPermit 持有者可签发 EffectPermit（TASK-RACE-001）                     PARTIAL PASS 候选
  → 签发 CAS PLANNED→PERMITTED + 一次性 dispatch token（二次消费 fail-closed）        PARTIAL PASS 候选
  → cancel 后迟到 dispatch 类型化拒绝；已消费 token 不得伪装未执行                    PARTIAL PASS 候选
  → slot 闭合 EFFECT_CLOSED/EFFECT_UNKNOWN/NO_EFFECT；UNKNOWN 跨重启阻塞              PARTIAL PASS 候选
  → finalize 收紧：任何 open/unknown slot 禁止关闭 permit；schema v1→v2 无损迁移      PARTIAL PASS 候选
```

`B-TASK` 第三个切片（B-TASK-003，议题 31 条 4 完整化与条 5–6 语义层 + 条 7 effect 维度）：

```text
EFFECT_UNKNOWN → QUARANTINED tombstone（head 冻结、禁新 winner、重放同 lifecycle）   PARTIAL PASS（本地，21 测试）
  → adoption 限权 RECONCILE_CLOSE_OR_QUARANTINE_ONLY（禁新 permit/dispatch）          PARTIAL PASS
  → reconcile：UNKNOWN → EFFECT_CLOSED | CONFIRMED_NO_EFFECT | 回 QUARANTINED          PARTIAL PASS
  → 跨 Attempt effect history（同事务追加、seq 无洞、fence 严格推进、回读）             PARTIAL PASS
  → required 成功语义完整（EFFECT_CLOSED+断言 | CNA+绑定证明；skip 绝不 COMMITTED）     PARTIAL PASS
  → 三点崩溃窗口 + effect 表组故障矩阵（议题 31 条 5–6 测试层）                        PARTIAL PASS 候选（并行切片，11 测试）
```

`B-TASK` 组织与提交绑定切片（B-TASK-004/005，议题 31 条 8 前置）：

```text
TaskGroup membership generation/root CAS + Admission/Removal Receipt                  PARTIAL PASS 候选（B-TASK-004）
  → 树状取消 + ALL/ANY 聚合 + quarantine 父组降级                                    PARTIAL PASS 候选
  → WriteSet/CommitPermit 捕获当前 membership generation/root/policy                  PARTIAL PASS（B-TASK-005）
  → EffectPermit/dispatch/finalize 前 membership 漂移 fail-closed                     PARTIAL PASS
  → TaskCommitReceipt-shaped record 逐位继承 binding + v4→v5 无损迁移                 PARTIAL PASS
  → Artifact staged revision + Artifact 域内 publication receipt                    PARTIAL PASS（B-ARTIFACT-002）
  → TaskAuthority immutable Artifact publication plan + permit write-set binding     PARTIAL PASS（B-TASK-006A）
  → publication receipt 强绑定消费 + PUBLISHING/READY 重启状态                       PARTIAL PASS（B-TASK-006B）
  → 发布前 TaskAuthority 授权 + grouped membership freeze                            PARTIAL PASS（B-TASK-006C）
  → READY-only prepared finalize + nested TaskCommitReceipt + restart replay          PARTIAL PASS（B-TASK-006D）
  → cross-authority coordinator + crash/restart automatic convergence                 PARTIAL PASS（B-TASK-006E）
  → coordinator transaction-abort fault isolation + repair convergence                PARTIAL PASS（B-TASK-006F）
  → best-effort pending scan + per-plan failure isolation/reporting                    PARTIAL PASS（B-TASK-006G）
  → TaskAuthority-owned recovery worker decision                                      ACCEPTED（ADR-0004）
  → startup scan + periodic retry/backoff + lifecycle health                           PARTIAL PASS（B-TASK-006H）
  → durable retry/escalation ledger + deterministic jitter                             PARTIAL PASS（B-TASK-006I）
  → worker durable scheduling integration + operations health summary                  PARTIAL PASS（B-TASK-006J）
  → durable alert acknowledgement Receipt + unacknowledged gauge                        PARTIAL PASS（B-TASK-006K）
  → typed/sanitized SystemControl recovery schema                                        PARTIAL PASS（B-SCHEMA-014）
  → TaskAuthority handler + ServiceDirectory + Unix local IPC                            PARTIAL PASS（B-TASK-006L）
  → backend-neutral metrics exporter                                                      PARTIAL PASS（B-TASK-006M）
  → bounded rejection mapping + Unix denied response + Windows named-pipe success/replay PARTIAL PASS（B-TASK-006L；21st 三平台 + MSRV run 32588868965、Pages 32588868943 已过，22nd 本地三语言 conformance）
  → real Capability/peer authority + Principal attestation + trusted-clock anti-replay  DEFERRED（B-CONTROL/Receipt authority）
  → worker/dual-authority real VFS + process crash fault matrix                            PARTIAL PASS（B-TASK-006N）
  → durable TaskSnapshotReceipt + attempt binding                                          PARTIAL PASS（B-TASK-006O）
  → TaskWriteSet authority-first decision                                                  ACCEPTED（ADR-0005）
  → shared nominal identity spine                                                          PARTIAL PASS（B-TASK-006P）
  → Process/AgentInstance/IsolationDomain durable binding                                  PARTIAL PASS（B-PROCESS-001）
  → Resource/Driver/Reservation durable binding                                            PARTIAL PASS（B-RESOURCE-001）
  → Principal/ControlDomain/signing-key durable authority                                  PARTIAL PASS（B-IDENTITY-001）
  → Capability issue/attenuate/revoke authority                                            PARTIAL PASS（B-CAPABILITY-001）
  → Semantic Assertion target/event admission authority                                    PARTIAL PASS（B-SEMANTIC-001）
  → Semantic canonical IntentSpec body identity                                            PARTIAL PASS（B-SEMANTIC-002A）
  → Semantic SpecEvent durable admission                                                   PARTIAL PASS（B-SEMANTIC-002B）
  → TaskStore self-participant registry                                                    PARTIAL PASS（B-TASK-007A）
  → Artifact/Semantic authority endpoint proofs                                             PARTIAL PASS（B-TASK-007B1）
  → TaskAuthority verified participant registration CAS                                    PARTIAL PASS（B-TASK-007B2）
  → Driver gateway + Resource/Ledger endpoint proofs                                       PARTIAL PASS（B-TASK-007C1）
  → TaskAuthority verified Driver/Resource registration CAS                               PARTIAL PASS（B-TASK-007C2）
  → EffectPermit + Task Receipt participant binding/revalidation                          PARTIAL PASS（B-TASK-007D1）
  → authority-verified snapshot/read-set seal + artifact head readback                      PARTIAL PASS（B-TASK-008A）
  → Process/AgentInstance/IsolationDomain owner binding + endpoint proof                    PARTIAL PASS（B-TASK-008B1）
  → Semantic event + Resource Reservation owner readback                                    PARTIAL PASS（B-TASK-008B2）
  → planned effect durable seal + permit exact binding                                 PARTIAL PASS（B-TASK-008C1）
  → planned effect owner endpoint proof + frozen registry membership                   PARTIAL PASS（B-TASK-008C2A）
  → Artifact proposed-write + publication plan binding                                 PARTIAL PASS（B-TASK-008C2B）
  → Semantic append declaration + direct durable AdmissionReceipt binding              PARTIAL PASS（B-TASK-008C2C）
  → Optional Semantic DurabilityReceipt owner binding                                  PARTIAL PASS（B-TASK-008C2D）
  → Semantic append owner-proof revalidation at Task finalize                         PARTIAL PASS（B-TASK-008C2E）
  → Semantic expected admission-policy owner binding                                  PARTIAL PASS（B-TASK-008C2F）
  → Resource Reservation owner revalidation before permit freeze                       PARTIAL PASS（B-TASK-008C2G-RES）
  → Artifact head owner revalidation before permit freeze                              PARTIAL PASS（B-TASK-008C2G-ART）
  → Process binding owner revalidation before permit freeze                            PARTIAL PASS（B-TASK-008C2G-PROCESS）
  → Resource activation receipt owner readback + restart replay                       PARTIAL PASS（B-RESOURCE-002）
  → Resource strict consume high-water + immutable receipt                           PARTIAL PASS（B-RESOURCE-003）
  → Resource QUARANTINED freeze + immutable receipt                                  PARTIAL PASS（B-RESOURCE-004）
  → Effect-closed 证明下双重记账 finalize/refund 结算 + immutable receipt             PARTIAL PASS（B-RESOURCE-005：QUARANTINED→FINALIZED reconciliation 解冻 + finalize 表组 F1–F4 故障矩阵）
  → Resource activation→consume→finalize 跨重启生命周期前缀                         PARTIAL PASS（B-RESOURCE-005 增量，`9e57694`）
  → Semantic admission outbox owner-consistent transport readback                     PARTIAL PASS（B-SEMANTIC-003）
  → Semantic outbox owner-bound monotonic ACK writer                                  PARTIAL PASS（B-SEMANTIC-004）
  → Operation owner-derived endpoint proof/readback                                   PARTIAL PASS（B-OP-FENCE-002）
  → Operation durable prepare→activate + cancel/generation fence restart replay        PARTIAL PASS（B-OP-FENCE-002 增量，`f6530fc`）
  → Operation endpoint TaskWriteSet/participant registry binding                       PARTIAL PASS（B-TASK-008C2G-OP）
  → Semantic publication receipt producer                                             PARTIAL PASS（B-SEMANTIC-005）
  → TaskAuthority Semantic publication consumer + nested TaskCommitReceipt             PARTIAL PASS（B-TASK-008C2G-SEM）
  → Mixed Effect + Semantic unified TaskAuthority finalize hook                         PARTIAL PASS（B-TASK-008C2G-SEM）
  → Semantic-only cross-authority restart coordinator                                   PARTIAL PASS（B-TASK-008C2G-COORD）
  → Mixed Effect envelope + cross-authority recovery                                    PARTIAL PASS（B-TASK-008C2G-COORD）
  → Durable local authority lease/term/fencing primitive                                 PARTIAL PASS（B-TASK-008C2G-COORD，schema v27）
  → Opt-in CommitPermit/terminal lease binding                                          PARTIAL PASS（B-TASK-008C2G-COORD，schema v28）
  → Semantic-only high-level lease path                                          PARTIAL PASS（B-TASK-008C2G-COORD，schema v28）
  → Exact local OS peer credential pre-gate                                      PARTIAL PASS（B-SCHEMA-005 增量）
  → Same-term lease-bound adoption/reconcile guard                                PARTIAL PASS（B-TASK-008C2G-COORD，schema v29）
  → New-term local FROZEN_FOR_TAKEOVER fence + exact local root             PARTIAL PASS（B-TASK-008C2G-COORD，schema v30）
  → Lease-bound local TaskAuthorityAssignment baseline                         PARTIAL PASS（B-TASK-008C2G-COORD，schema v31）
  → Pending local TakeoverReceipt + old assignment fence                         PARTIAL PASS（B-TASK-008C2G-COORD，schema v32）
  → Per-endpoint barrier receipt observation contract                            PARTIAL PASS（B-TASK-008C2G-COORD，schema v33）
  → Canonical exact-fence member manifest                                      PARTIAL PASS（B-TASK-008C2G-COORD，schema v34）
  → Read-only local barrier coverage view                                       PARTIAL PASS（B-TASK-008C2G-COORD，schema v34）
  → Lease/takeover 表组 F1–F4 故障注入矩阵（kill-9 中断/commit 后崩溃/IoErr/ENOSPC/静默丢写/撕裂尾部/解除后继续） PARTIAL PASS（B-TASK-008C2G-FAULT，7 测试，三平台 CI 已过 run 31962738904）
  → v28/v29 lease-binding 写路径故障矩阵（签发/finalize/adoption 三写事务） PARTIAL PASS（B-TASK-008C2G-FAULT 增量，7 测试，三平台 CI 已过 run 31963113968）
  → Barrier observation principal 签名验证（KeyPurpose=2 + schema v36 signed record + coupled signer 列） PARTIAL PASS（B-TASK-008C2G-BARRIER-SIG，7+4 测试，本地全绿）
  → 签名写路径 F1–F6 故障注入矩阵 + term-3 反重放不可构造性 PARTIAL PASS（B-TASK-008C2G-BARRIER-SIG 增量，7 测试，三平台复验已过 run 32104369935）
  → TakeoverControl 跨进程提交服务（schema 第 5 注册 + handler crate + ExactPeerAuthorizer peer 门控 + IPC 幂等 replay + 错误→SabiFailure 映射表） PARTIAL PASS（B-TASK-008C2G-IPC，6+1 测试，三平台 + MSRV 已过 run 32111164855）
  → Takeover 完成与 successor assignment 激活（schema v37 整表拷贝 + 窄化 immutable trigger + complete_authority_takeover + 全签名门） PARTIAL PASS（B-TASK-008C2G-COMPLETION，9 测试，三平台 + MSRV 已过 run 32115886849）
  → Cross-term adoption（旧 quarantined permit） PARTIAL PASS（B-TASK-008C2G-CROSS-TERM-ADOPTION，schema v38，本地核心 reconcile/close/v3 finalize）
  → TS/Python conformance + Windows named pipe round-trip PARTIAL PASS（B-TASK-008C2G-IPC-CONFORMANCE，三平台 + MSRV 已过 run 32192662820）
  → TakeoverControl 多 caller 并发线性化 PARTIAL PASS（B-TASK-008C2G-IPC-CONCURRENCY，三平台 + MSRV 已过 run 32194086430）
  → TakeoverControl IPC `IOERR`/`ENOSPC` 故障映射与同 key 恢复 PARTIAL PASS（B-TASK-008C2G-IPC-FAULT-MAPPING，9 项，本地与三平台 + MSRV 已过 run 32196354141）
  → TakeoverControl IPC `PowerLossAfter` 静默丢写与同 key 恢复 PARTIAL PASS（B-TASK-008C2G-IPC-POWERLOSS，10 项，本地与三平台 + MSRV 已过 run 32197845869）
  → TakeoverControl IPC 提交后进程 kill/restart 与同 key 恢复 PARTIAL PASS（B-TASK-008C2G-IPC-CRASH-RESTART，本地 TS/Python conformance 与三平台 + MSRV run 32229735359 已过）
  → TakeoverControl IPC 真实 Unix/named-pipe 多连接压力 PARTIAL PASS（B-TASK-008C2G-IPC-MULTI-CONNECTION，本地 TS/Python 8 连接 conformance 与三平台 + MSRV run 32235500125 已过）
  → TakeoverControl IPC WAL 撕裂尾部恢复 PARTIAL PASS（B-TASK-008C2G-IPC-WAL-TAIL，本地 TS/Python conformance 与三平台 + MSRV run 32374724436、Pages run 32374724524 已过）
  → TakeoverControl IPC 32 连接 × 4 轮 bounded soak PARTIAL PASS（B-TASK-008C2G-IPC-HIGH-CONNECTION-SOAK，本地 TS/Python conformance 与三平台 + MSRV run 32400691280、Pages run 32400691270 已过）
  → TakeoverControl IPC 提交前/后 × SIGTERM/SIGKILL 信号级崩溃矩阵 PARTIAL PASS（B-TASK-008C2G-IPC-SIGNAL-CRASH-MATRIX，本地 TS/Python conformance 与三平台 + MSRV run 32448381893、Pages run 32448381900 已过）
  → TakeoverControl IPC 固定 seed 随机延迟崩溃矩阵 PARTIAL PASS（B-TASK-008C2G-IPC-RANDOM-CRASH-MATRIX，本地 TS/Python conformance、三平台 + MSRV run 32562950737、Pages run 32562950732 已过）
  → TakeoverControl IPC 分钟级长时 soak PARTIAL PASS（B-TASK-008C2G-IPC-LONG-SOAK，本地与手动三平台 workflow run 32570025502 均完成 TS/Python 默认 60 秒目标压力、8 轮 × 32 连接、每语言 2048 调用；常规三平台 + MSRV/Pages 亦成功）
  → TakeoverControl IPC 外部 supervisor CSPRNG 时序终止 PARTIAL PASS（B-TASK-008C2G-IPC-EXTERNAL-TIMING-KILL，本地 macOS TS/Python 各 8 trials、三平台手动 workflow 32584668341、常规 Rust + MSRV CI 32584611547 与 Pages 32584611605 均通过）
  → Semantic publication coordinator 故障前缀/重启矩阵 PARTIAL PASS（B-TASK-008C2G-COORD-SEM-FAULT-1，本地 9 项与常规 Rust + MSRV CI 32584611547、Pages 32584611605 均通过；故障模型仍仅为本地 SQLite/VFS）
  → Semantic pending restart scan PARTIAL PASS（B-TASK-008C2G-COORD-SEM-RESTART-SCAN，本地 5 项，三平台 + MSRV Rust CI 32614979438、Pages 32614979403、Schema fuzz smoke 32614979395 均通过）
  → TakeoverControl `handle_for_ipc` typed adapter + ordinary caller migration PARTIAL PASS（B-TASK-008C2G-IPC-TYPED-ADAPTER，本地 10 项；conformance crash-hook server 保留 outcome-bearing Result；Rust cross-platform/MSRV 32624822987、Pages 32624822965 均成功）
  → Recovery metrics single-snapshot + sink failure matrix PARTIAL PASS（B-TASK-006M-METRICS-SNAPSHOT，metrics 专属 3 项、本轮新增 2；Rust cross-platform/MSRV 32624822987、Pages 32624822965 均成功）
  → SystemControl recovery metrics cross-language deterministic golden PARTIAL PASS（B-SCHEMA-014-METRICS-GOLDEN，Python/TypeScript fixed bytes；Rust cross-platform/MSRV 32624822987、Pages 32624822965 均成功）
  → Mixed Effect + Semantic pending restart convergence PARTIAL PASS（B-TASK-008C2G-COORD-SEM-MIXED-RESTART，本地 5 项；Rust cross-platform/MSRV 32624822987、Pages 32624822965 均成功）
  → Mixed Effect + Semantic fault-prefix/restart matrix PARTIAL PASS（B-TASK-008C2G-COORD-SEM-MIXED-FAULT，本地 7 项=4 baseline+3 新增；Rust cross-platform/MSRV 32627556597、Pages 32627556621 均成功）
  → Artifact publication pending restart scan PARTIAL PASS（B-TASK-008C2G-COORD-ARTIFACT-RESTART-SCAN，本地正常扫描 + 多记录故障前缀共 2 项；最新 Rust cross-platform/MSRV 32629828391、Pages 32629828373 均成功）
  → Semantic durable recovery ledger（schema v42 表组 + CAS + due scan/resume + 告警面 + F1–F4 故障矩阵 + 台账损坏自愈） PARTIAL PASS（B-TASK-008C2G-UNIFIED-RECOVERY，W26-001，本地 16 项定向 + 全量门 218 二进制）
  → 统一 worker 双域驱动 + 按域 Faulted/health 分列 + 无 caller 重启收敛 PARTIAL PASS（B-TASK-008C2G-UNIFIED-RECOVERY，W26-002，本地 7 项定向）
  → 统一 TaskCommitReceipt 五变体读侧聚合 + 确定性 digest PARTIAL PASS（B-TASK-008C2G-UNIFIED-RECOVERY，W26-003，本地 4 项定向）
```

议题 31 证据门条 1–7 的 Task/Effect 核心语义至此全部具有至少 H3 级本地证据；TaskGroup membership generation/root 已由 B-TASK-004 实现，WriteSet/CommitPermit/TaskCommitReceipt 的 permit-time 组绑定与漂移围栏已由 B-TASK-005 取得局部 H3 证据，Artifact staged revision 与 Artifact 域内 publication receipt 已由 B-ARTIFACT-002 取得局部 H3 证据。条 8 的本地双 authority 路径已经具备 TaskAuthority publication authorization、Artifact publication nested Receipt、READY-only terminal transaction、重启收敛和逐 plan 故障隔离（B-TASK-006A–006G）；B-TASK-006H–006O 继续证明 recovery lifecycle、durable ledger/alert、typed control/metrics、dual-authority crash recovery 与 TaskSnapshotReceipt；[B-TASK-006P](../evidence/stage-b/b-task-006p-shared-nominal-identity-spine.md) 收敛共享 typed identity，[B-PROCESS-001](../evidence/stage-b/b-process-001-durable-execution-binding-authority.md) 建立 Process/AgentInstance/IsolationDomain generation/fence authority，[B-RESOURCE-001](../evidence/stage-b/b-resource-001-driver-reservation-binding-authority.md) 建立 Driver/Device/Quote/Reservation pre-dispatch binding authority，[B-IDENTITY-001](../evidence/stage-b/b-identity-001-principal-key-authority.md) 建立 Principal/ControlDomain/signing-key validity、撤销与真实 Semantic signature verification，[B-CAPABILITY-001](../evidence/stage-b/b-capability-001-durable-attenuation-authority.md) 建立 issue/delegate/revoke 与 verified-signer reference monitor，[B-SEMANTIC-001](../evidence/stage-b/b-semantic-001-durable-assertion-admission.md) 将前置权威接入 canonical Assertion append，[B-SEMANTIC-002A/002B](../evidence/stage-b/b-semantic-002b-durable-spec-event-admission.md) 冻结 IntentSpec identity 并建立 signed durable SpecEvent admission。[ADR-0005](./adrs/0005-task-write-set-authority-first.md) 的前置 authority/participant registry 链已取得局部 H3 证据；B-TASK-008A 完成 snapshot/read-set seal，B-TASK-008B1 完成 Process owner binding，B-TASK-008B2 完成 Semantic/Resource owner readback，B-TASK-008C1 完成 planned effect 的 durable seal 与 sealed-root permit exact binding，B-TASK-008C2A 完成 owner endpoint proof 与 permit 前 frozen registry membership，B-TASK-008C2B 完成 Artifact proposed-write 与 publication plan 的局部 binding，B-TASK-008C2C 完成 Semantic append declaration 与直接 Durable AdmissionReceipt 的局部 binding，B-TASK-008C2D 完成可选 Semantic DurabilityReceipt owner binding，B-TASK-008C2E 完成终结前 owner-proof re-read guard，B-TASK-008C2F 完成 expected admission-policy owner binding 的局部证据，B-TASK-008C2G-OP 完成 Operation endpoint 的 schema v24、registry 接线与 permit 前 owner 复核，B-TASK-008C2G-SEM 完成 Semantic publication consumer、nested receipt 与本地混合 v3 终结 hook，但 **complete TaskWriteSet 仍未完成**，下一验收门转为跨 authority prepare/finalize coordinator 与 recovery。现有证据仍只覆盖单节点本地 reference authority，不得外推为完整 Identity/Keychain、通用 Capability 系统、五类完整 Semantic store、Trust View、Ledger、真实 Driver enforcement、硬件掉电、分布式原子事务、跨 term 接管或 Slice K 完成。

2026-09-13 W26 增量：[B-TASK-008C2G-UNIFIED-RECOVERY](../evidence/stage-b/b-task-008c2g-unified-recovery.md) 把 ADR-0013 的有界收敛半边补齐为 Artifact/Semantic 两域均自动——schema v42 Semantic 恢复台账（CAS/退避/Escalated/告警面 + F1–F4 故障矩阵 + 台账行丢失自愈重扫）、worker `durable_cycle` 双域驱动与按域 Faulted（无 caller 重启收敛到唯一终态）、统一 `TaskCommitReceipt` 五变体读侧聚合与确定性 digest。上段「下一验收门转为跨 authority prepare/finalize coordinator 与 recovery」中的 recovery 半边至此两域均自动；**下一验收门更新为 Resource/Operation 的 prepare/finalize 入口评估（W27+ 候选，届时若有三域样本再评估台账泛化）**。complete TaskWriteSet 仍未完成，本增量不改变该口径。

`B-TASK-008C2G-RES` 已把 Resource Reservation owner readback 推进到 permit freeze 前；它仍是局部安全门，不代表 Resource activation/finalize 或完整 TaskWriteSet 已完成。
`B-TASK-008C2G-ART` 又把 Artifact write head readback 推进到 permit freeze 前；它仍是局部安全门，不代表 Artifact publication receipt consumption 或完整 TaskWriteSet 已完成。
`B-TASK-008C2G-PROCESS` 又把 Process/AgentInstance/IsolationDomain owner binding 与 endpoint proof readback 推进到 permit freeze 前；它仍是局部安全门，不代表跨 authority Process lifecycle 或完整 TaskWriteSet 已完成。
`B-RESOURCE-002` 又为 ACTIVE Reservation 提供 immutable activation receipt 的 owner 回读与重启 replay；它仍是局部安全门，不代表 Task 消费、Resource finalize 或完整 TaskWriteSet 已完成。
`B-SEMANTIC-003` 又为 admission outbox 提供 owner-consistent transport 回读；它仍是局部安全门，不代表 ACK、Semantic checkpoint/publication 或完整 TaskWriteSet 已完成。
`B-SEMANTIC-004` 又为 admission outbox 提供 owner-bound 单调 ACK writer；它仍是 transport observation，不代表 checkpoint/publication 或完整 TaskWriteSet 已完成。
`B-RESOURCE-003` 又为 strict ACTIVE Reservation 提供单调 consume high-water 与 immutable receipt；它仍是局部安全门，不代表 Resource finalize/refund 或完整 TaskWriteSet 已完成。
`B-RESOURCE-004` 又为缺少 effect-closed final usage 证明的 ACTIVE Reservation 提供 QUARANTINED freeze 与 immutable receipt；它仍是保守冻结边界，不代表 Resource finalize/refund 或完整 TaskWriteSet 已完成。
`B-OP-FENCE-002` 又为 durable Operation registration row 提供 owner-derived endpoint proof/readback；它仍是局部 owner 证据，不代表 Operation prepare→activate、TaskWriteSet 接线或 Channel endpoint 已完成。

`B-TASK-008C2G-OP` 又把该 Operation proof 接入 TaskWriteSet per-effect endpoint、participant registry 和 permit 前 owner 复核；它仍不代表 Operation prepare→activate/dispatch、Channel endpoint、publication receipt 或完整 TaskCommitReceipt 已完成。

多语言 SDK 扩展按 [`B-SDK-LANG-EVAL`](./language-sdk-support-plan.md) 单独晋级：Go 与 C# 的 generation/golden 探针与独立 IPC PoC 自 2026-08-04 起后移至 `B-TASK`/EffectPermit 纵切面通过之后（议题 31/32 顺序变更），不在只有 generated types 时宣称“已支持”；Rust/TypeScript/Python 三语言现有 PARTIAL PASS 证据保持有效。

`B-OUTBOX` 的已验收条件（供追溯）：commit 前无 wake；崩溃重放不丢失、不制造旧 generation wake；duplicate 无第二次逻辑唤醒/reconciliation；bounded queue 不阻塞 writer/cancel；测试覆盖 current/late/cancel-before-dispatch/crash-restart 场景；Evidence 已同步三 PoC 集成缺口并保持 `PARTIAL_PASS` 直到故障注入通过。

## 6. 阶段退出门映射

| Exit gate | 当前结论 |
|---|---|
| `ROAD-B-001` 第三方 Application 安装/更新/卸载 | 局部推进：install/disable/update/uninstall/rollback 已有单节点 H3（[B-APPLICATION-001](../evidence/stage-b/b-application-001-installation-authority.md)–[B-APPLICATION-004](../evidence/stage-b/b-application-004-rollback.md)）；运行中 Task activity-gate 拒绝 fresh uninstall/rollback（commit `e709753`，[B-APPLICATION-003](../evidence/stage-b/b-application-003-uninstall.md) §W16-001）PARTIAL PASS；Slice K uninstall（commit `fc5d7f1`）+ **uninstall 后显式 orphan GC**（commit `daafa75`，§W17-001）+ **install 自动 orphan GC 前缀**（install-scoped pass 默认开启可旁路，commit `048d9ab`，§14，W22-001）PARTIAL PASS；**`[PKG-UPDATE-001]` SameMajor compatibility window**（commit `69aab73`，[B-APPLICATION-002](../evidence/stage-b/b-application-002-update.md) §7）+ **SameMinor compatibility window**（commit `82e4eb7`，§8，W19-001）PARTIAL PASS；W27-D 真实活动门、W28-E 自动 GC tick、W29-E migration runner/health check/原子切换、W30-D teardown 链、W33-A 工具链 + W33-C conformance kit + W33-B 第三方全周期样板（[W33-H 评审](../evidence/stage-b/reviews/w33h-road-b001-b002.md)：构造性证明成立、PARTIAL 近收口）已落；载荷执行面与 `nlos package install` CLI 待做；slice-k-demo 09d 登记 defect 已处置（[B-SLICE-K-001 §17](../evidence/stage-b/b-slice-k-001-end-to-end.md)，RISK-B-12 closed，分支 `fix/w34-09d-defect` 未 push） |
| `ROAD-B-002` Application 多 Process、后台 Task、UI Surface | 局部推进：后台 Task durable 登记最小前缀（schema v5、`register_background_task`/`inspect_background_tasks`，commit `7225313`，[B-APPLICATION-005](../evidence/stage-b/b-application-005-background-task-registration.md)）+ **多 Process binding 登记**（commit `8c6dd00`，[B-APPLICATION-006](../evidence/stage-b/b-application-006-process-binding.md)）+ **Slice K inspect 接线**（commit `4849cd3`，[B-SLICE-K-001](../evidence/stage-b/b-slice-k-001-end-to-end.md) §11）+ **全链 registration inspect 断言**（commit `689d557`，§12，W20-002）+ **双 process binding inspect 读回**（commit `10719a3`，§13，W21-002）PARTIAL PASS；W29-F 第二 Process spawn→kill 全链（双活三层 + 真 POSIX kill + 隔离 + replay）+ W30-D teardown/关联下沉 + **W32-F UI Surface 声明→呈现**（唯一硬缺口闭合，[W33-H 评审](../evidence/stage-b/reviews/w33h-road-b001-b002.md)）已落，PARTIAL；Windows 实杀（B6-2 同源）、生命周期 NL 动词、supervisor unregister 登记 |
| `ROAD-B-003` 双 Attempt、cancel/commit、handle 泄漏、snapshot、provider cache、effect fence | 局部推进：双 Attempt 唯一 CommitPermit、cancel/commit 线性化、effect fence 四态与 quarantine/reconcile、树状取消、permit-time 组绑定/漂移围栏及 Artifact staged publication 已有单节点 H3，B-TASK-001 已有三平台证据（B-TASK-001~005、B-ARTIFACT-002）；**W26 统一恢复面**（[B-TASK-008C2G-UNIFIED-RECOVERY](../evidence/stage-b/b-task-008c2g-unified-recovery.md)：schema v42 Semantic 恢复台账 + worker 双域自动收敛（无 caller 重启收敛/按域 Faulted/台账自愈）+ 统一 TaskCommitReceipt 读侧聚合，commits `e5203c7`..`2b51d28`，全量 218 二进制/1177 passed/0 failed/11 ignored、fmt/clippy 双 0）把 ADR-0013 有界收敛半边补齐为两域均自动（单机 H3；CI 待 push 后触发）PARTIAL PASS；**W27–W33 收官波闭合**：ADR-0017 定案并实现（Resource 有界 coordinator v43 + 三域 worker；Operation verify 半边负门）、[W30-A 六域混合写集闭环验收](../evidence/stage-b/b-task-008c2g-complete-writeset.md) + W30-C provider 降级/投机 fence（[B-DRIVER-001](../evidence/stage-b/b-driver-001-mock-provider-plane.md)）、W27-A/G8 三域恢复运维面 IPC/CLI/metrics 全可达；handle 泄漏/snapshot 漂移三平台复验随本增量 CI run |
| `ROAD-B-004` 10K/100K logical TaskNode、working-set、pressure/reclaim、rehydrate | 局部推进：ScaleProfile 骨架 + `TASK_PROFILE_10K` 实跑（commit `0bb6095`，[B-TASK-SCALE-001](../evidence/stage-b/b-task-scale-001.md)）+ `TASK_PROFILE_100K` 常量与 `#[ignore]` 100K 注册探针（commit `1affa6b`）+ **pressure/reclaim 声明式骨架**（commit `8c73def`，§6）+ **working-set admission gate 最小前缀**（commit `7e01ce7`，§7）+ **reclaim advisory 前缀**（commit `1b41afb`，§8，W19-004）+ **reclaim 执行最小前缀**（首 phase `RebuildableCache` 规划，`WorkingSetReclaimExecution`，commit `dfdf6b0`，§9，W20-004）+ **reclaim execution outcome 前缀**（`WorkingSetReclaimOutcome` 仅 issued-permit 读回，commit `c83c6c2`，§10，W21-004）+ **`max_task_nodes` admission gate 前缀**（net-new 注册 consult + replay bypass，commit `e6ec3ef`，§11，W22-004）PARTIAL PASS；**W28–W31 声明面全链落地**：nlos-plan 状态权威（G1）+ manifest 模板面（G6/PLAN-OVERRIDE-001）+ TaskSpec 关联字段/维度正规化 + resolver（G4）+ 物化门（G3）+ residency + 两层调度器 + 10K/100K 逻辑 TaskNode 惰性有界实测 + working-set 比例矩阵 + rehydrate 三档实测（[W31-G 评审](../evidence/stage-b/reviews/w31g-road-b004-gates.md)：G1–G6 全 SATISFIED-WITH-BOUNDARIES，边界=debug/test profile 单平台等具名项） |
| `ROAD-B-005` Task Manager 多层手动控制与 NL/GUI/CLI 同路 | 局部推进：NL 四命令同义词 + ExportMetrics + **InspectProcess** NL/CLI（commit `e40de48`）+ **InspectTask socket parity + InspectResource NL/CLI**（commit `b75d8c5`，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W17-005）+ **六命令 EN/ZH 同义词扩展**（commit `ee7363a`，§W18-005）+ **inspect 同义词 `查看 健康`**（commit `3c12370`，§W19-005）+ **`检查健康`/`检查 健康`**（commit `c4567c2`，§W20-005）+ **`health status`/`健康状态`/`健康 状态`**（commit `76cf285`，§W21-005）+ **`task status`/`任务状态`/`任务 状态` + `resource status`/`资源状态`/`资源 状态`**（commit `e09ff64`，§W22-005）已有单节点 H3；**pause/resume/cancel + kill/throttle/reclaim 变体与三条真实执行路径**（W28-D/W29-D 已并入本分支，§W28-D/§W29-D）+ **B5-3 各层 inspect 补齐**（本次提交 §W32-G：TaskGroup/TaskNode/ExecutionFiber/Topic/Operation 五 typed Receipt 视图 + NL/CLI 三路 parity）已有单节点 H3；W28-D/W29-D 全命令面 + 真实执行接线、W32-A..F Trusted GUI 全链、W32-C 四路径 parity 钉死（20 命令家族）已落；GUI 真机战役（computer-use 清单）与多层手动调度深度登记 |
| `ROAD-B-006` 100K dormant Fiber、阻塞隔离、crash propagation、Activation meter | 局部推进：100K fiber、cancel/late-callback、structured join/detach、process crash 合同层 + runtime terminal 门（`a69e709`）、Activation meter（`c3b2a10`）、阻塞 I/O 负向（`9b262f3`）、**批量 cancel 传播**（process `520cfce`）、**platform kill 合同层**（process `89b14a5`）+ **AlreadyTerminated + inspect 读回**（process `0ca7251`，W19-P）+ **POSIX platform kill 最小前缀**（process `207ddd2`，W20-P）+ **Windows platform kill adapter 前缀**（process `1a8baea`，W21-P）+ **supervisor pid 注册表前缀**（`SupervisorPidRegistry` 单调代次栅栏 + `pid_map()` 直喂 adapter，process `a1da2e0`，W22-P）、**`backpressure_wait`/`suspended` 生命周期**（runtime `2332ce7`，§6.8）+ **lifecycle 10K 探针**（runtime `8425be7`，§6.10，W19-006）+ **lifecycle 100K 探针实跑**（runtime `aa71d6c`，§6.11，W20-006）+ **lifecycle meter aggregate inspect 前缀**（runtime `ba9e3c9`，§6.12，W21-006）+ **OpenMetrics 文本 exposition 前缀**（runtime `f81e57f`，§6.14，W22-006）+ **Activation meter 10K/100K ignore 探针实跑**（runtime `a82cd5b`/`2236e26`，§6.9.3–§6.9.4）已有单节点 H3；W27-C runtime 批量 cancel 联动 + late-callback 矩阵、W27-F wake latency/fairness 确定性测试已落；Windows platform kill CI 步骤已接（W28-F，windows leg 首跑绿 run `35511878717`）；B6-4 跨平台 supervisor、B6-5 完整 BirthDecision、runtime kill receipt 消费登记；仍为 `PARTIAL_PASS` |

阶段 B 当前总体状态：**`EXITED`（2026-09-21，W34-D）**——维护者对退出评审包（§6.5.5 五条件 + 六门裁定 + P0=0）回复「继续」批准退出；生产量级声明（PID 级 Agent 容量 / coroutine 级大规模并发）按各门原文禁令仍以 release-profile/多平台复测为前置，移交清单见 §6.5.6。

## 6.5 阶段 B 收官编排计划（W27 起 → 阶段退出门）

> 2026-09-20 编排。本节把 §3 主要未决项、§5 下一验收门与 §6 退出门缺口，按 [v0.5 §28.2 必须交付清单与退出门](../design/06-架构设计总纲-v0.5.md#282-阶段-b单机通用应用平台) 汇总为到阶段 B 退出的完整波次编排。
>
> 滚动细化纪律：W27–W34 已于 2026-09-20 全量细化到车道级（议题 35 经 [ADR-0016](./adrs/0016-task-plan-declaration-surface.md) 定案后解除 W28+ 主题级占位）；每波屏障（定向门 + 全仓测试 + fmt/clippy 双 0 + 本表 §3/§5/§6 同步 + 三平台 CI/Pages）后允许重排后续波车道，但已登记车道的变更/删除必须在增量日志留痕。本节不改变 §5「唯一主线 `IN_PROGRESS` 工作包」约束与 §7 更新协议；实现完成仍以增量日志与 §3/§4 行为准，本节只承诺编排不承诺完成。
>
> 派发纪律（2026-09-20 补充，真依赖提前解锁）：车道派发按真依赖就绪集推进、不按波次批次——(1) 入度以 **VERIFIED**（定向门通过 + 审查 clean）计零，仅 completed 不触发解锁；(2) 写集锁：写集与任一 in-flight 车道相交即不可派，共享文件（含本进度单）仍按渐进式披露 §6.1 单一 integrator 合并、禁止并行双写；(3) 就绪集内按关键路径优先派发（最宽铺开不保证最短 makespan，Graham 异常）；(4) 跨波晋升：后续波车道若依赖全部满足（含已 ACCEPTED 的决策类信息依赖，如 ADR-0016）且写集空闲，可晋升进当前波执行，须在增量日志留痕；依赖未决结论（如 W27-B 评估）的车道不得提前；(5) 波次屏障保留为验证/记账/重规划点（全仓门 + 本表同步 + 重排后续车道），不因提前解锁豁免，晋升车道随当前波屏障一并验收；(6) §5「唯一主线 `IN_PROGRESS`」不变——晋升车道并入当前波记账，不开第二主线。本纪律与 dash T2 调度器同语义（入度归零 + 写集锁 → 可派发集，dash spec §11），项目层先行采用。
>
> 工具链波次（仓库级工具，如 dash 插件）使用 T 编号（T1 起，见 2026-09-20 第九十增量登记），不占用本节 W 车道号。

### 6.5.1 剩余工作总清单（按退出门归组）

**ROAD-B-003（complete TaskWriteSet 与 provider 面收口）**

| # | 事项 | 来源 |
|---|---|---|
| B3-1 | semantic 恢复运维面接线：SABI 契约扩展 + semantic 域 metrics/Acknowledge/CLI 通道 + 三语言 conformance | W26 终审补登（W27 首选车道） |
| B3-2 | Resource/Operation 跨 authority prepare/finalize 入口评估（ADR-0013 三域样本），采纳则实现 coordinator | §5 W26 段（W27+ 候选） |
| B3-3 | complete TaskWriteSet 六域闭环（Effect/Artifact/Semantic/Resource/Operation/Channel 混合写集 → 唯一 permit → 统一 TaskCommitReceipt） | §5 长注 |
| B3-4 | 最小 provider driver plane（确定性 fake provider + 真实 IPC）→ provider cache 降级与投机副作用 fence 测试 | §6 B-003 行（provider 面未落地，两项暂不适用） |
| B3-5 | W26 CI/Pages run 补登；handle 泄漏/snapshot 漂移与新增切片三平台复验 | §6 B-003 行 |

**ROAD-B-004（TaskPlan 声明面与规模证据）**

| # | 事项 | 来源 |
|---|---|---|
| B4-1 | ~~议题 35 用户决策~~ **已解除**（2026-09-20 定案 B+C 组合，[ADR-0016](./adrs/0016-task-plan-declaration-surface.md) ACCEPTED） | 议题 35 §9 / ADR-0016 |
| B4-2 | TaskPlan/TaskNode 声明面实现 + TaskSpec 自由字段（Slice K application↔task 关联下沉） | §6 B-004 行 / B-SLICE-K 未决项 |
| B4-3 | Dependency Resolver 最小版（拓扑排序 + 环检测 fail-closed） | §28.2 |
| B4-4 | 惰性物化接线（TaskNode→Process/AgentInstance 按需物化；复用 working-set/`max_task_nodes` admission） | §28.2 / B-TASK-SCALE-001 |
| B4-5 | Context residency 分级最小版（METADATA/COLD/WARM/HOT/RUNNING） | §28.2（议题 28） |
| B4-6 | 单机分层 Scheduler 最小版（足以支撑 benchmark 的两层形态） | §28.2（议题 28） |
| B4-7 | working-set 比例 benchmark（10K/100K × 不同 active 比例矩阵） | ROAD-B-004 门 |
| B4-8 | pressure/reclaim controller 实执行 + checkpoint/rehydrate benchmark | ROAD-B-004 门 / §6 |
| B4-9 | 10K/100K logical TaskNode benchmark（挂声明面；waiting Fiber 不冒充 TaskNode） | ROAD-B-004 门 |

**ROAD-B-005（多层手动控制与 GUI）**

| # | 事项 | 来源 |
|---|---|---|
| B5-1 | pause/resume/cancel/kill/throttle/reclaim ControlCommand 变体 + typed Receipt | §6 B-005 行 |
| B5-2 | 控制操作执行接线：pause→Process suspend；kill→platform kill adapter；throttle→ResourceDemand/ScaleProfile；reclaim→WorkingSetReclaim | §6 B-005 行 |
| B5-3 | 各层 inspect 补齐（TaskGroup/TaskNode、ExecutionFiber、Topic/Operation） | ROAD-B-005 门 |
| B5-4 | Tauri 可信 Task Manager 最小 GUI（经 SystemControl IPC，与 NL/CLI 同 Receipt） | §28.2 / B-CONTROL 未决项 |
| B5-5 | Resource Monitor 与可信权限 UI 最小版 | §28.2 |
| B5-6 | GUI↔NL↔CLI Receipt parity 钉死测试 | ROAD-B-005 门 |

**ROAD-B-006（runtime 收口）**

| # | 事项 | 来源 |
|---|---|---|
| B6-1 | runtime 侧 fiber 批量 cancel 联动（process 侧已落地） | §6 B-006 行 |
| B6-2 | Windows 实机 platform kill（CI 复验） | §6 B-006 行 |
| B6-3 | wake latency/fairness 测试 | §3 B-RUNTIME 未决项 |
| B6-4 | 跨平台 supervisor spawn/suspend/kill（POSIX SIGTERM 已有） | §3 B-RUNTIME/B-PROCESS 未决项 |
| B6-5 | 完整 BirthDecision | §3 B-RUNTIME 未决项 |

**ROAD-B-001（第三方 Application 全周期）**

| # | 事项 | 来源 |
|---|---|---|
| B1-1 | 真实 Task activity 探针接线（`ActiveTaskActivityProbe` → TaskAuthority 真实查询） | §6 B-001 行 |
| B1-2 | 自动 GC 触发（install-scoped pass 已有，缺周期/阈值触发） | §6 B-001 行 |
| B1-3 | PKG migration runner + health check + 原子切换 | §6 B-001 行 |
| B1-4 | Package SDK/打包工具链 + 开发者文档 | ROAD-B-001 门 |
| B1-5 | 第三方样板 Application 全周期演示（非内核视角开发→安装/更新/卸载）= 退出门构造性证据 | ROAD-B-001 门 |

**ROAD-B-002（多 Process 与 UI Surface）**

| # | 事项 | 来源 |
|---|---|---|
| B2-1 | Application 第二 Process spawn→platform kill 全链 | §6 B-002 行 |
| B2-2 | UI Surface 声明与最小呈现（与 B5-4 GUI 同车道） | §6 B-002 行 |
| B2-3 | 多 Process/IsolationDomain Slice K 接线演示 | §6 B-002 行 |

**横切（§28.2 必须交付 + 管理机制）**

| # | 事项 | 来源 |
|---|---|---|
| X-1 | Notification 最小服务（Topic/Channel/Wait 之上薄服务层）与 Search 最小服务 | §28.2（Notification 有基础，Search 未启动） |
| X-2 | 最小 Task Space（完整桌面归阶段 D） | §28.2（未启动） |
| X-3 | SDK/debugger/conformance 收口：Go/C# 探针解封执行（末位）；最小 debugger 调试面 | §28.2 / B-SDK-LANG-EVAL |
| X-4 | claims/risks/evidence 机器台账（[管理机制 §8](./README.md#8-需求与证据台账)；Slice K 已验证字段充分性，解除「不批量生成」前提） | §3 B-MGMT 未决项 |
| X-5 | 三平台 CI/Pages 复验与 run 链接补登（每波屏障固定动作） | §7 协议 |
| X-6 | 真实掉电分层证据推进（层 2 dm-flakey workflow 已有；M4/M6/M8 校准） | B-STORE-FS-SEMANTICS-001 |

### 6.5.2 关键依赖链

```text
ADR-0016（议题 35 已定案）→ B4-2 声明面（W28-A 状态面 / W28-B 模板面）→ { B4-3 Resolver、B4-4 惰性物化、B4-5 residency、B4-9 TaskNode benchmark、B2-3/Slice K 关联下沉 }
B3-2 入口评估 → 跨 authority coordinator → B3-3 complete TaskWriteSet → ROAD-B-003 收口
B3-4 provider 面 → { provider cache 降级、投机副作用 fence } → ROAD-B-003 六项全关
B5-1 命令变体 → B5-2 执行接线 → { B5-4 Task Manager GUI、B5-5 权限 UI/Resource Monitor、B2-2 UI Surface } → ROAD-B-005
B1-4 Package SDK → B1-5 第三方样板 → ROAD-B-001
B6-1..B6-5 相互独立可并行 → ROAD-B-006
六门 Evidence 齐 → X-4 claims 全量回填 → 未知风险清单 + P0 清零 → 阶段 B 退出评审（6.5.5）
```

### 6.5.3 波次编排（W27–W34 全量车道级）

每波固定屏障（[PD-ORCH-004]）：全部车道定向门通过 → 全仓 `cargo test --workspace --no-fail-fast` + fmt/clippy 双 0 → §3/§5/§6 与增量日志同步 → 三平台 CI/Pages 复验并回填 run 链接。同波写集冲突处理：共享 crate 车道由单一 integrator 串行合并（表内标注「串行位」），其余车道独立 worktree/CARGO_TARGET_DIR 并行。

**W27（定向波）**——六车道写集两两不相交，可并行：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W27-A | B3-1 semantic 恢复运维面接线 | nlos-schema、nlos-system-control、nlos-task、gen/ | semantic 域 `Escalated`→人工 resume 经 IPC/CLI 全链可达；semantic metrics/ack 不再借用 artifact 命名；三语言 conformance golden；既有恢复面测试零回归 |
| W27-B | B3-2 Resource/Operation prepare/finalize 入口评估 | docs/management（ADR 草案/评估记录，无代码写集） | 采纳或否决决策 + 理由；采纳则给出 W28-C 实现切片定义；三域样本是否需要台账泛化一并裁定 |
| W27-C | B6-1 runtime fiber 批量 cancel 联动 | nlos-runtime-tokio | 批量 cancel 传播 + late-callback 矩阵；runtime 定向门全绿 |
| W27-D | B1-1 真实 Task activity 探针接线 | nlos-application、nlos-task | uninstall/rollback 门改经真实 TaskAuthority 查询；两 crate 定向门绿 |
| W27-E | X-4 机器台账起步 | docs/management + claims/risks/evidence 索引文件 | schema 定稿 + stage-b 现有 evidence 回填索引 + Claim≤Evidence lint 脚本首版 |
| W27-F | B3-5 W26 CI/Pages run 补登 + B6-3 wake latency/fairness | docs + nlos-runtime-tokio | W26 三平台/Pages run 链接入 §3 对应行；wake latency/fairness 测试绿 |

**W28（声明面启动 + TaskWriteSet 前置波）**——依 ADR-0016 与 W27-B 结论：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W28-A | nlos-plan authority 骨架（B4-2 状态面；ADR-0016 决定 2）：自有 SQLite、域分隔 PlanId/TaskNodeId 派生、`plan_revisions` immutable digest 链、`plan_nodes` durable metadata 与状态机迁移凭证 | 新 crate `nlos-plan` | G1 证伪测试（已执行节点 revision 不可改写）；重启 replay + 幂等键；kill-window 精简矩阵 |
| W28-B | manifest tasks 模板段（B4-2 模板面；决定 1）：package manifest additive 扩段 + 验签 golden + 模板→TaskPlan proposal 编译（同一 schema） | nlos-application、nlos-artifact | G6：旧签名包仍可验装（负路径硬门）；新段 additive golden；PLAN-OVERRIDE-001 编译等价 |
| W28-C | Resource 跨 authority prepare/finalize coordinator（B3-2 实现半边，依 W27-B 采纳；否决则本车道按评估结论重定义） | nlos-task、nlos-resource 接线（nlos-task 串行位 1） | 重启收敛唯一终态；kill-window 矩阵沿用 B-TASK-008C2G-RES-COMMIT 模式 |
| W28-D | ControlCommand pause/resume/cancel 变体 + typed Receipt（B5-1 前半） | nlos-system-control、nlos-schema（additive `frozen: false` 条目） | NL/CLI/direct receipt 逐字节相等；三语言生成同步 |
| W28-E | 自动 GC 触发（B1-2）：周期/阈值触发 pass + 独立幂等键 + 健康计数 | nlos-artifact | 触发幂等；孤儿零误删回归；可停用旁路 |
| W28-F | Windows 实机 platform kill CI 复验（B6-2） | .github workflow / 文档 | Windows runner kill 矩阵绿；run 链接回填台账 |

**W29（接线与维度正规化波）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W29-A | TaskSpec 最小关联字段 additive 迁移 + ScaleProfile 维度正规化（决定 3/4；G5 前半）：`application_id` + plan revision 引用；`max_task_nodes`→TaskNode 计数、Task 注册保留第二维度 | nlos-task schema（串行位 2，波内屏障 1 先行） | 引用落库；旧路径零回归；TASK_PROFILE_10K 口径切换显式注明 |
| W29-B | Dependency Resolver（B4-3；决定 5）：typed selector→带版本/generation handle、环检测 fail-closed、immutable 解析 receipt | nlos-plan | G4 证伪测试；receipt 重放幂等 |
| W29-C | Operation 跨 authority prepare→activate 接线（B3-2 Operation 半边） | nlos-task、nlos-store 接线（nlos-task 串行位 3，波内屏障 2） | 重启 replay；cancel/generation fence 保持 |
| W29-D | kill/throttle/reclaim 变体 + 执行接线（B5-1 后半 + B5-2）：kill→SupervisorPidRegistry/platform kill、throttle→ResourceDemand、reclaim→WorkingSetReclaim | nlos-system-control、nlos-process、nlos-resource（读接线） | 每变体 typed Receipt 且执行路径真达对应 authority |
| W29-E | PKG migration runner + health check + 原子切换（B1-3） | nlos-application | 同 major 迁移演练 + 回滚路径 + 健康检查 |
| W29-F | 第二 Process spawn→platform kill 全链（B2-1） | nlos-process、nlos-slice-k | spawn→运行→kill→binding 终态→重启 replay |
| W29-G | Go/C# golden 探针解封执行（X-3 前半，末位） | sdk/ 探针 | 双语言 Envelope 家族 golden byte-equal |

**W30（ROAD-B-003 收口波）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W30-A | complete TaskWriteSet 六域闭环验收（B3-3）：Effect/Artifact/Semantic/Resource/Operation/Channel 混合写集 seal→唯一 permit→finalize→统一 TaskCommitReceipt | nlos-task 验收测试 | 全域 e2e + 故障矩阵；replay 只信 Task 行 |
| W30-B | 最小 provider driver plane（B3-4 前半）：确定性 fake provider + 真实 IPC + durable operation 面接线 | 新 crate（driver-mock 前缀） | register/dispatch/complete 全链 + 重启 replay |
| W30-C | provider cache 降级 + 投机副作用 fence 测试（B3-4 后半，依 W30-B，波内串行链） | 同上 + 测试 | ROAD-B-003 六项最后两项语义门全绿 |
| W30-D | Slice K Task/Process teardown + NL 接线 + 关联下沉验证（B2-3；Slice K 缺口 1 关闭） | nlos-slice-k | uninstall→teardown 链；NL 控制真实走 Slice K 全链 |
| W30-E | 三平台复验 + ROAD-B-003 Evidence 落档（B3-5 收口） | docs/evidence、本表 | 三平台 + MSRV + Pages run 链接；§6 B-003 行更新 |

**W31（ROAD-B-004 收口波）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W31-A | 惰性物化门完整实现（B4-4；G3）：ELIGIBLE/WAITING/MATERIALIZING 状态推进 + verify-then-commit 物化请求 + 窗口收缩 checkpoint/evict | nlos-plan、nlos-task 接线（波内屏障 1 先行） | G3 证伪测试；物化门崩溃窗口故障矩阵 |
| W31-B | working-set 比例 benchmark（B4-7）：10K/100K × active 比例矩阵 | nlos-task benchmark | 比例矩阵数据落 evidence；admission 不退化 |
| W31-C | checkpoint/rehydrate benchmark + reclaim 实执行（B4-8） | nlos-runtime-tokio、nlos-task | rehydrate 实测数据；reclaim 执行闭环 |
| W31-D | 10K/100K logical TaskNode benchmark（B4-9；G2/G5 后半） | nlos-plan benchmark | 100K METADATA_ONLY 惰性有界（RSS/metadata 上界）；Task 注册近似退役注明 |
| W31-E | Context residency 分级最小版（B4-5）：METADATA/COLD/WARM/HOT/RUNNING + evict | nlos-plan | 分级读回 + evict 边界测试 |
| W31-F | 分层 Scheduler 最小版（B4-6）：Global/Worker 两层 + 物化窗口调度 | nlos-plan 或 runtime 侧 | 窗口收缩联动 W31-A；调度决策可 inspect |
| W31-G | ROAD-B-004 门证据评审（G1–G6 逐门 Evidence review） | docs/evidence、本表 | 六门各有 review 记录；§6 B-004 行更新 |

**W32（ROAD-B-005/002 GUI 波）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W32-A | Tauri 壳 + SystemControl IPC 接入 + inspect 读侧（B5-4 读半边） | 新 `desktop/`（Tauri） | 真实 IPC 走 authenticated 入口；inspect 数据与 CLI 一致 |
| W32-B | GUI 授权操作 + Receipt 展示（B5-4 写半边） | desktop/ | pause/cancel/kill/throttle/reclaim 真实下发 ControlCommand |
| W32-C | GUI↔NL↔CLI Receipt parity 钉死（B5-6） | 测试 | 三路径 Receipt 逐字节相等测试入库 |
| W32-D | 可信权限 UI 最小版（B5-5 前半）：授权/预算/成本可见 | desktop/ | 权限变更 UI 可见且与 authority 一致 |
| W32-E | Resource Monitor 最小版（B5-5 后半）：OpenMetrics 消费 + 展示 | desktop/ | 消费既有 metrics 面，无新控制路径 |
| W32-F | UI Surface 声明与最小呈现（B2-2） | nlos-application、desktop/ | Application 声明 surface→窗口呈现最小链 |
| W32-G | 各层 inspect 补齐（B5-3：TaskGroup/TaskNode、ExecutionFiber、Topic/Operation） | nlos-system-control | 每层 inspect Receipt 齐；§6 B-005 行更新。**DONE**（2026-09-21：五视图 SABI v1.5 additive + 四真实适配器 + NL/CLI 三路 parity，[B-CONTROL-003](../evidence/stage-b/b-control-003-nl-prefix.md) §W32-G） |

**W33（ROAD-B-001 生态波 + 最小服务）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W33-A | Package SDK/打包工具链（B1-4）：`nlos package build/verify` CLI + 开发者文档 | 新 tools/ 或 sdk 扩展 | 样板包可构建、可验签 |
| W33-B | 第三方样板 Application 全周期演示（B1-5）：非内核视角开发→签名→安装→运行→更新→卸载 | examples/ + evidence | ROAD-B-001 构造性证据；全程不触内核内部 API |
| W33-C | conformance kit for packages（X-3 中） | tools/ | 包结构/manifest/验签一致性检查器 |
| W33-D | Notification 最小服务（X-1 前半）：Topic/Channel/Wait 薄服务层 + 订阅面 | 新 crate `nlos-notify`（薄层） | 订阅/投递/ack 全部经既有 Topic 权威 |
| W33-E | Search 最小服务（X-1 后半）：语义原子/断言索引 + 只读查询面 | 新 crate `nlos-search` | 只读查询；零 semantic 权威写入 |
| W33-F | 最小 Task Space（X-2）：任务列表/详情只读视图 | desktop/ | 复用 Task Manager 读侧 |
| W33-G | 最小 debugger 调试面（X-3 后）：fiber snapshot/replay inspect CLI + 事件流回放 | tools/ | 快照检查/回放可跑 |
| W33-H | ROAD-B-001/002 门证据评审 | docs/evidence、本表 | 两门 review 记录；§6 行更新 |

**W34（退出评审波）**：

| 车道 | 事项 | 主要写集 | 验收门 |
|---|---|---|---|
| W34-A | 六门证据矩阵补漏与 Evidence review（B1–B6 全门） | docs/evidence | 每门 review 记录齐；无缺门 |
| W34-B | claims/risks/evidence 全量回填 + Claim≤Evidence lint 全绿（X-4 收口） | management yaml | lint 全绿；反例保留 |
| W34-C | 未知风险清单 + P0 清零确认 | management | 清单显式；P0 为零或经批准豁免 |
| W34-D | 阶段 B 退出评审与明确批准（唯一保留用户门）+ §6 状态翻转 + 移交阶段 C 项登记 | 本表 §6 | 6.5.5 五条件逐一满足并留痕 |

### 6.5.4 决策点状态（2026-09-20 更新）

1. **议题 35 TaskPlan 声明面：已解除。** 2026-09-20 用户授权按编排建议直接采纳讨论推荐倾向：B（独立 `nlos-plan` authority）为主 + C（manifest 模板段）组合，A 否决、D 收缩路径；六项参数定案见 [ADR-0016](./adrs/0016-task-plan-declaration-surface.md)（ACCEPTED）。B4-2 起（W28-A/W28-B）车道 READY。
2. **最小服务裁剪边界：已确认默认口径。** X-1 Notification=Topic 薄层、Search=只读查询面；X-2 Task Space=只读视图；X-3 debugger=snapshot/replay inspect CLI——按 W33 车道所列最小版执行；后续收紧/放宽在波屏障经增量日志留痕。
3. **保留用户门**：W34-D 阶段 B 退出评审与明确批准；以及波次执行中新出现的不可逆/跨模块决策（按[管理机制 §7](./README.md#7-评审与决策机制)晋升 ADR 后再进实现）。

### 6.5.5 阶段 B 退出评审门

§6「阶段 B 当前总体状态」从 `IN_PROGRESS / NOT EXITED` 翻转，必须同时满足：

1. ROAD-B-001..006 六门各有 Evidence review 记录（证据等级按 v0.5 H0–H8 分级），无一 P0 未决风险；
2. claims/risks/evidence 机器台账全量回填，Claim≤Evidence lint 通过；
3. 未知风险清单显式列出，各项有 owner 与缓解措施；
4. [管理机制 §7](./README.md#7-评审与决策机制)「Stage 退出或 production claim」要求的 Evidence review + 未知风险清单 + 明确批准完成；
5. 本节全部车道 DONE，或经批准显式移交阶段 C 并在本节登记。

### 6.5.6 移交阶段 C 清单（2026-09-21，W34-D 批准随附）

退出评审中具名、未在本阶段闭合的登记项，全部显式移交：

1. slice-k-demo STEP 09d defect 根因处置（RISK-B-12 升级条款随行：若证明为生产 GC 误收在册 blob 即升 P0 并重开退出前提）——**已处置**（2026-09-21，merge `87ef288` 已推 origin/main，[B-SLICE-K-001 §17](../evidence/stage-b/b-slice-k-001-end-to-end.md)：durable 取证证明收集者为 W22-001 install-scoped pass 合法收集构造性 orphan（receipt 在册、referenced blob 全存活、W28-E tick 零触发），P0 升级条款经证排除、RISK-B-12 已 closed；demo 级修复 + 解掩的 STEP 12b 键带碰撞修复 + 2 条回归钉死，demo 全程 EXIT=0、136 passed/0 failed）；
2. 载荷执行面 + `nlos package install` CLI（B-001 边界）——**样板应用载荷执行接线与 CLI 全周期闭环已证**（2026-10-25，W35-P2 + W38-P2 + W65-CAPP-PAYLOAD，[C-APP-PAYLOAD-001](../evidence/stage-c/c-app-payload-001-sample-cli-execution.md)：`examples/sample-app` 与 `nlos-package` `install/run/update/uninstall` 跨代际载荷回执与卸载后 fail-closed 全链闭合；客户机 Wasm/ELF 指令沙箱执行面为独立边界）；
3. GUI 真机战役（computer-use 清单：面板/focus/送对话/statusline/hooks 实时性/HTML/降级三连）；Windows GUI——**跨平台工业工作站五阶段交互战役、CJK IME 组合态探针与 1000 轮零泄漏浸泡测试已证**（2026-10-28，`W73-D-GUI-CAMPAIGN` + `W73-D-A11Y-I18N`，[D-GUI-CAMPAIGN-001](../evidence/stage-d/d-gui-campaign-001-cross-platform-workstation-campaign.md) + [D-A11Y-I18N-001](../evidence/stage-d/d-a11y-i18n-001-wcag22-aria-and-bilingual-conformance.md)：真实 Windows 10.0.26200 宿主与跨平台战役套件闭合多窗口平铺、代际焦点围栏、`Z4` 安全审批、底栏水位唤醒、降级三连、中日英 IME 防误触与长稳 `O(visible_rows)<=64` 零泄漏，`U-3` 闭合、`RISK-B-06` 分域收口）；
4. Windows live-child 实杀测试（`taskkill /F /T` 成功路径无真实子进程断言——W28-F 只闭合「CI 复验已跑」半维）——**同权限父子进程树与 B2-1 双活隔离已证**（2026-10-24，W62-CWINKILL 合入 `236ff827`，[b-process-003 §13](../evidence/stage-b/b-process-003-crash-propagation.md)：真实 Windows 宿主验证父+子双 PID 终止且同机兄弟进程树 100% 存活，`RISK-B-10` 降级 `partial`，保留跨权限/Job Object breakaway 残域）；
5. release-profile + 多平台（Linux/Windows）规模复测与 CI 化（全部规模数字现为 debug/test 单平台 macOS 口径；PID 级容量与 coroutine 级并发生产声明以此为前置）——**三平台 CI `--release` 管线与实跑数字均已回填验证**（2026-09-21 merge `09c0832` 管线前片 + 2026-10-26 `W66` [C-BENCH-001](../evidence/stage-c/c-bench-001-road-c002-distributed-benchmark.md) Windows `--release` 8-Cell 分片基准 + **2026-10-29 `W76` `e77c094` 将 `workflow_dispatch` Run [40868357139](https://github.com/cty12356541/llmos/actions/runs/40868357139) Ubuntu / macOS / Windows 三平台 `--release` 五探针 `--nocapture` 实测数字完整回填至 [B-SCALE-RELEASE-001](../evidence/stage-b/b-scale-release-001.md) §6.1，闭合 `U-1` 多平台 CI `--release` 五探针基线半边**；无边界生产容量口号禁令与 `1M_LOGICAL` 裸金属/WAN 边界维持并结转阶段 E [stage-e-progress.md](./stage-e-progress.md) §E.1.3）；
6. 100K 级 cancel/batch-cancel 探针、多 worker wake fairness、端到端墙钟分布——**三探针前片已合入**（2026-09-21，merge `4df55d6`，[B-RUNTIME-002 §6.19](../evidence/stage-b/b-runtime-002-fiber-scale.md)）；O(n²) 终态 purge 家族与 100K wake 风暴仍开（owner：后续 C-RUNTIME-SCALE）；
7. G4 生态 selector 半边（Package/Skill/Tool/Model/Artifact/Topic/外部服务）；G3 Namespace/ResourceContract/fanout 从 digest 升结构化——**前半已合入**（2026-09-21，merge `8b91419`，[B-PLAN-001 §12](../evidence/stage-b/b-plan-001-declaration-surface.md)）；Topic/Skill/Tool/Model/外部服务与 G3 enforcement 仍开（owner：后续 C-SELECTOR）；
8. apply 侧 TaskNode 维 admission consult（现仅物化半边）；Task-reclaim × plan-residency 轴互连；PINNED tier；调度器自身规模探针；100K@50% cell 与回收再入场矩阵——**四 residual 已合入**（2026-09-22，merge `8ed592a`，[B-PLAN-001 §13](../evidence/stage-b/b-plan-001-declaration-surface.md) / [B-TASK-SCALE-001 §15](../evidence/stage-b/b-task-scale-001.md)）；`nlos-system-control` 夹具仍调 `apply_plan_revision`（park，owner：后续 write-set / assembler）；
9. provider 面真实载体替换确定性 mock + transport 跨平台 + payload codec 冻结通道——**独立 OS 子进程 Provider Worker、跨平台认证 IPC 与 ADR-0024 载荷通道冻结已证**（2026-10-25，W65-CPROVIDER-REAL，[ADR-0024](./adrs/0024-driver-provider-payload-codec-freeze.md) + [C-PROVIDER-001](../evidence/stage-c/c-provider-001-real-process-provider-codec.md)：`nlos.sabi.DriverProvider` v1.0 冻结、`nlos-provider-worker` Unix Socket / Windows Named Pipe ADR-0011 认证 IPC、子进程崩溃 `ProviderCache` 降级重放与 `[TASK-PROVIDER-001]` 隔离姿态门控；外部商用云 LLM HTTP SDK 与硬件 TEE 根验真属部署适配层边界）；
10. runtime kill receipt 消费与 Activation meter 联动；B6-4 跨平台 supervisor spawn/suspend/kill；B6-5 完整 BirthDecision——**三子项已合入**（2026-09-22，merge `c45bd10`，[W36-P10](../evidence/stage-b/w36-p10-c-runtime-proc.md)）；Windows supervisor 实杀臂未在本机跑（owner：C-WIN-KILL / 三平台 CI）；
11. Application 层控制面与生命周期 NL 动词（uninstall/disable application）；supervisor 自动 pid 发现/unregister——**前片已合入**（2026-09-21，merge `f49c5a8`，[B-CONTROL-003 W35-P11](../evidence/stage-b/b-control-003-nl-prefix.md)）；Application inspect GET + supervisor pid 发现仍开（owner：后续 C-APP-CONTROL）；
12. `restore_process` 复活链、干净退出终态路径、teardown 并发竞争面、teardown/NL kill 幂等键同源；
13. TS/Python conformance 对 SABI v1.2–v1.5 新臂/新视图的 golden 钉死——**DONE**（2026-09-21，merge `5c6f4c7`，[B-SCHEMA-002 §6](../evidence/stage-b/b-schema-002-cross-language-generation.md) 收口证据；U-14 退役；与 stage-c §C.3.2 #13 对齐）；
14. 夜间 scale-probe 既有失败（自 2026-09-13，blocking_io_negative 探针）专项排查——已排查修复并经跨平台稳定化复证（[B-RUNTIME-002](../evidence/stage-b/b-runtime-002-fiber-scale.md) §6.18：根因为进程级线程读数 × libtest 默认并发的测量方法学缺陷 + 10K 档 `+2` 标定错误，本地双模式 3/3 绿；实际自 09-06 首夜即败，非 09-13；2026-09-22 dispatch run [35560466719](https://github.com/cty12356541/llmos/actions/runs/35560466719) 五 job 首全绿，merge `ebbeddc`/`4df55d6`/`3d423c3`；**2026-10-29 `W75` `a49a708..481ae0f` 跨平台测试与并发串行槽加固 push Run [40843567735](https://github.com/cty12356541/llmos/actions/runs/40843567735) 9/9 全绿 + `W76` `workflow_dispatch` Run [40868357139](https://github.com/cty12356541/llmos/actions/runs/40868357139) 13/13 全部 `completed / success` 含三平台 `Scale probe (include-ignored)` 与 `Scale probe release`，诚实区分 `workflow_dispatch` 与夜间 `schedule` 常设守护**）；
15. 多 Cell / 分布式（阶段 C 本体）；Notification/Search 超最小面扩展；完整桌面（Task Space 全量枚举 IPC 面、五层 desktop 派发）——**多 Cell C-core（单机多进程域 + 跨物理主机 `C-XHOST` 扩展域）、Notification/Search 超最小面扩展及生产消费方全链解冻、以及阶段 D 完整自然语言桌面（`D-core` 八大工作包 + `[ROAD-D-001]` 非开发者多应用端到端门禁）均已 100% 实证闭环，且阶段 C 与阶段 D 已于 `2026-10-29` `W76` 经维护者显式批复正式 `EXITED` 并进入阶段 E**（2026-10-26 至 2026-10-29，W65–W76：[C-SEARCH-001](../evidence/stage-c/c-search-001-non-authoritative-checkpoint-search.md)、[C-NOTIFY-001](../evidence/stage-c/c-notify-001-task-lifecycle-action-token.md)、[C-UNFREEZE-001](../evidence/stage-c/c-unfreeze-001-search-notify-production-wiring.md)、[C-ROAD-001](../evidence/stage-c/c-road-001-partition-restart-migration-gate.md)、[C-BENCH-001](../evidence/stage-c/c-bench-001-road-c002-distributed-benchmark.md)、跨物理主机 `C-XHOST-001..005` [C-XHOST-001](../evidence/stage-c/c-xhost-001-mtls-transport-and-fence-handshake.md)..[C-XHOST-005](../evidence/stage-c/c-xhost-005-chaos-proxy-and-h6-multi-machine-gate.md) 与 [W73 阶段 C 独立终审](../evidence/stage-c/reviews/w73-stage-c-xhost-exit-review.md)；阶段 D 桌面 [D-TOKENS-001](../evidence/stage-d/d-tokens-001-workstation-tokens-and-sota-kit.md)、[D-IPC-001](../evidence/stage-d/d-ipc-001-twelve-domain-enum-and-symmetry.md)、[D-COMPOSITOR-001](../evidence/stage-d/d-compositor-001-five-plane-tiling-wm-and-session.md)、[D-OMNIBAR-001](../evidence/stage-d/d-omnibar-001-command-intent-palette-and-multimodal.md)、[D-TRUSTED-UI-001](../evidence/stage-d/d-trusted-ui-001-z4-consent-chooser-and-taint-clipboard.md)、[D-TASK-SPACE-001](../evidence/stage-d/d-task-space-001-l1-l3-disclosure-dag-and-attempts.md)、[D-NOTIFY-SEARCH-001](../evidence/stage-d/d-notify-search-001-action-token-spotlight-and-offline.md)、[D-CONTROL-SETTINGS-001](../evidence/stage-d/d-control-settings-001-twelve-domain-tree-and-settings-cas.md)、[D-A11Y-I18N-001](../evidence/stage-d/d-a11y-i18n-001-wcag22-aria-and-bilingual-conformance.md)、[D-GUI-CAMPAIGN-001](../evidence/stage-d/d-gui-campaign-001-cross-platform-workstation-campaign.md)、[D-ROAD-001](../evidence/stage-d/d-road-001-non-developer-multi-app-e2e-gate.md) 与 [W74 阶段 D 独立终审](../evidence/stage-d/reviews/w74-stage-d-exit-gates.md)；`W75`/`W76` 远端全矩阵 CI Run [40843567735](https://github.com/cty12356541/llmos/actions/runs/40843567735) 9/9 / Run [40868357139](https://github.com/cty12356541/llmos/actions/runs/40868357139) 13/13 全绿，机器台账 `ledger-schema v1.3` `ed64ae3` `116` claims / `188` evidence-index 全绿，主线移交阶段 E [stage-e-progress.md](./stage-e-progress.md) + [ADR-0027](./adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md)）；
16. 真实硬件掉电与 M4/M6/M8 模型校准（层 3+）；
17. 生产 signing key custody / enforcement-gateway reconciliation authority（ADR-0017 约束 4 的终态承载）——**不可导出 KEK 托管与网关有界对账已证**（2026-10-25，W64-CCUSTODY，[C-CUSTODY-001](../evidence/stage-c/c-custody-001-key-custody-gateway-reconciliation.md)：`SigningKeyCustodyVault` + `EnforcementGatewayReconciliationAuthority` `Provisional` / `FinalNonSupersedeable` 双域收敛；硬件 HSM/TPM 隔离保留为部署边界）。

## 7. 进度更新协议

以后每个实现或验证工作包完成时，必须在同一个 canonical commit 中同步：

1. 更新本表的状态、日期、commit、Evidence 和未决项；
2. 更新对应 ADR/PoC 或当前规范的实现缺口；
3. 更新“当前下一验收门”，确保只有一个主线 `IN_PROGRESS` 工作包；
4. 重新运行与风险相称的测试，并记录命令和结果；
5. 若状态从 `PARTIAL_PASS` 晋升为 `DONE`，必须补齐 Evidence 范围和退出条件，不能只改状态文字；
6. 若发现反例，降低状态或 Claim，保留反例 Evidence，不得删除旧事实。

本表的 `最后更新`、状态、commit 和 Evidence 是一个 CAS 检查点；提交前必须确认 HEAD 没有漂移。任何只更新聊天、不更新本表的进度不视为项目 canonical 进度。

## 8. 关联权威入口

- 当前规范：[架构设计总纲 v0.5](../design/06-架构设计总纲-v0.5.md)
- 阶段管理：[项目管理机制](./README.md)
- 技术选型：[阶段 B 技术选型](./stage-b-technology-selection.md)
- 规则：[项目知识渐进式披露与自动 CRUD](./project-knowledge-progressive-disclosure.md)
- 阶段证据：[stage-b evidence](../evidence/stage-b)
