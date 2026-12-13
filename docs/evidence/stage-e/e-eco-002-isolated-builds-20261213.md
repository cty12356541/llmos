# 参考应用和驱动的树外构建与宿主升级复验

2026-12-13 · `DEL-ECO-DEPS` / `DEL-ECO-ISOLATED` · 基线 `36977aabc` · macOS arm64 · Rust 1.99.0 · H4

**四个交付根可以离开仓库构建。** 两个应用和两个驱动通过全目标依赖审计，在空构建目录中离线编译、测试。另在原宿主中重跑跨版本升级，8 个签名包及 8 份旁证未发生字节变化。新程序的业务输出和历史包的升级结果是两组独立证据。旧包载荷仍为测试材料，真实旧二进制执行待验。

依据为 [v0.5 §28.5](../../design/06-架构设计总纲-v0.5.md)、[ADR-0027 §2.4](../../management/adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md#L151) 与[首个双周](../../management/nlos-goal-delivery-plan.md#首个双周)。对应 `ROAD-E-001`、`E-MARKET-SANDBOX-H7` 和 `E-UPGRADE-GATE-ROADE001`。

## 01　先保留漏检证据

在[受评主线](./reviews/nlos-evaluation-20261213.md#样板依赖与封存)上，原 Python 审计返回空列表，Rust 测试通过。用两套新声明检查复查原清单时，各自报告同样的 18 条路径。原清单的 Python 自测退出 1，Rust 门退出 101。确认故障后才拆分交付包与宿主。原始清单可从 `36977aabc` 提取。

| 交付根 | 原私有依赖数 | 当前直接依赖 | 业务验收 |
|---|---:|---|---|
| field-survey-app | 8 | sha2 | 按路线汇总现场状态，拒绝重复检查项 |
| knowledge-observatory-app | 8 | sha2 | 生成首句摘要和倒排索引，拒绝重复 ID |
| openai-compat-driver | 2 | ecosystem-driver-kit | 解码流式响应，报告用量 |
| mcp-bridge-driver | 0 | ecosystem-driver-kit | 协商协议、调用工具、对账 |

原应用各依赖 nlos-application、artifact、identity、plan、resource、slice-k、task、types 八个内部库，原推理驱动依赖 nlos-resource 和 nlos-types。旧入口和测试迁到[应用宿主](../../../examples/ecosystem-apps/ecosystem-app-host/src/bin/)及[计量宿主](../../../tests/stage_e_road_e001_upgrade_gate/src/metering.rs)。独立工作区原锁与根依赖已漂移，更新各自锁后按锁验证，根锁未改。

## 02　两轮回归检查

1. [Python](../../../scripts/run_road_e001_upgrade_matrix.py) 与 [Rust](../../../tests/stage_e_road_e001_upgrade_gate/tests/manifest_audit/mod.rs) 从四个交付根遍历 Cargo 展开后的本地依赖，识别实际包名、别名、工作区继承、构建、开发、可选及其他平台声明。两套夹具都能拒绝 8 条违规路径，同时允许与交付根无关的宿主存在。
2. 独立复核用 `[patch.crates-io]` 把普通名称的注册表依赖改指仓内私有路径，其中一例仅对 Windows 生效。原声明检查漏掉两例，按当前平台解析也会漏掉另一平台。第二轮在两套正式门中追加锁定版本、启用全部特性且不筛平台的解析图检查。两例都被拒绝。允许的本地边仅为两个驱动直接依赖同级协议工具。
3. [树外验证](../../../scripts/verify_ecosystem_isolated.py) 比较迁出前后可达包的名称、版本和来源。复制交付包清单与源码，在临时目录离线测试和构建。宿主、内核、封存工具、签名包及历史构建目录都不复制。每个应用各跑两组不同输入，重新计算报告 SHA-256，要求结果不同、摘要准确。重复编号必须退出 2 且无业务输出。

## 03　验收结果

| 运行对象 | 通过 | 复验范围 |
|---|---:|---|
| Python 自测 | 8 | 空 Cargo 缓存下的声明和独立夹具、篡改、漏跑测试检测 |
| 树外程序与协议工具 | 36 | 应用 5、驱动及工具 31，另有 4 次有效和 2 次无效 CLI 输入 |
| 仓内应用工作区 | 16 | 上述应用 5、两宿主 8、封存器 3。与树外用例部分重叠 |
| 升级门 | 11 | 8 项集成验收及 3 项宿主计量测试，逐名检查，缺失或忽略任何一项均不能通过 |

两份宿主从已安装的种子生成 6 条巡检记录或 3 条来源索引，把当前应用库的输出写入 Artifact。升级后重开，核对第 3 版的字节和摘要，再继续修订。推理驱动输出合成 SSE 用量，宿主校验输入 600、输出 400（内含推理 100），防止重复扣费。超额、溢出、未完成流和冲突重放均有拒绝用例。未连接外部模型或核对服务商账单。

## 04　重跑

使用仓库锁定的工具链。先预取两工作区的全部目标依赖。树外编译阶段只使用本地缓存。执行升级门还需要独立升级宿主的依赖。以下命令从仓库根目录运行。

```sh
cargo fetch --locked --manifest-path examples/ecosystem-apps/Cargo.toml
cargo fetch --locked --manifest-path examples/ecosystem-drivers/Cargo.toml
cargo test --locked --workspace --manifest-path examples/ecosystem-apps/Cargo.toml
cargo test --locked --workspace --manifest-path examples/ecosystem-drivers/Cargo.toml
python3 -B scripts/verify_ecosystem_isolated.py
python3 -B scripts/run_road_e001_upgrade_matrix.py --self-test
python3 -B scripts/run_road_e001_upgrade_matrix.py --json
```

[应用输入与输出格式](../../../examples/ecosystem-apps/README.md) · [驱动与宿主边界](../../../examples/ecosystem-drivers/README.md) · [跨平台作业](../../../.github/workflows/rust-cross-platform.yml)

**下一次验收**由另一位操作者在没有源码的机器上安装签名程序，冻结后提供新数据，核对升级前后的启动入口、报告、用户修订和回执。当前证据不支持签署长期兼容或阶段退出。

## 05　首轮 CI 失败与脚本发现回归

2026-12-13 · `D13-CI-MODULE` · [主线首轮检查](https://github.com/cty12356541/llmos/actions/runs/49067758083) · `a54a6c93f`

三个平台的协议测试均因 `ModuleNotFoundError: No module named 'verify_ecosystem_isolated'` 退出 1。独立运行升级脚本时，Python 能找到脚本目录。[协议测试](../../../tests/conformance/schema/test_stage_e_ledger_and_roade001_gate.py)用文件路径和别名加载时，脚本所在目录并不自动进入模块搜索路径。前述单项复验漏掉了这个入口。三个系统后续独立运行的 SDK、升级门与树外构建均通过。该轮工作区测试被跳过，完整 CI 仍判为失败。

[升级脚本](../../../scripts/run_road_e001_upgrade_matrix.py)改为相对自身文件定位并加载同目录的验证器。回归测试以普通别名和带点别名加载，核对同一个验证器来源及 `sys.path` 未变。若同目录文件丢失或内部依赖损坏，保留原始异常。无关目录中存在同名模块也不能替代它。

从真正的 Git 检出目录重跑下面的命令。单纯的源码归档缺少 `git check-attr` 所需的仓库信息。

```bash
python -m unittest discover -s tests/conformance/schema -p 'test_*.py'
python -m scripts.run_road_e001_upgrade_matrix --self-test
python -I scripts/run_road_e001_upgrade_matrix.py --self-test
```

| 本地核对 | 实际结果 |
|---|---|
| macOS，Python 3.13，原检出 | 发现 21 项，含 1 项加载错误，测试模块内用例未能运行 |
| 修复后，分别用 LF 和自动 CRLF 检出 | 两份检出在仓库内外各通过 25 项。CRLF 为本地模拟 |
| 脚本、模块、仓库外隔离入口 | 各通过 8 项自测。另从 Rust 源提取 11 个必测名称。逐一标成忽略并补无关通过项，两种换行的 22 次替换都能检出 |
| 实际升级矩阵与树外构建 | 11 项通过，16 份封存保持不变。加入带图报告后，当前应用 10 项、驱动及工具 31 项在仓库外通过 |

第 03 节保留最初拆分时的数量。后续增加的应用用例见[离线带图报告](./e-data-001-offline-report-20261213.md)。正式跨平台结果以修复提交对应的作业为准。

## 06　三平台 CI 复验

2026-12-13 · 主线 `dde27903e` · [macOS arm64](https://github.com/cty12356541/llmos/actions/runs/49068943062/job/150937751920) · [Linux x86_64](https://github.com/cty12356541/llmos/actions/runs/49068943062/job/150937751931) · [Windows x86_64](https://github.com/cty12356541/llmos/actions/runs/49068943062/job/150937752010)

三个平台均通过 25 项 Python 协议测试、8 项升级脚本自测和 11 项宿主升级测试。第 05 节报错的模块已能由测试发现命令加载。下表为每个平台各自的通过数。树内外重复运行的用例不累加。

| 范围 | 应用工作区 | 驱动及协议工具 |
|---|---:|---:|
| 仓库内 | 21，含宿主 8 项、封存器 3 项 | 31 |
| 仓库外离线构建 | 10 | 31 |

树外共 41 项。另在命令行给每个应用各提供两组不同输入，核对结果摘要并验证重复编号被拒。巡检应用还通过了带 PNG 的报告编辑、离线检索与导出、损坏图片拒绝等检查。

升级矩阵核对 16 份封存文件。8 个历史签名包在升级前后的摘要相同，三个平台的结果一致。树外运行的是当前源码构建的程序。本轮未从历史签名包启动原应用二进制。
