# 桌面命令面板与工作站会话复验

2026-12-13 · `DEL-UX-TRACE` / `DEL-UX-LOCAL` / `DEL-UX-IDENTITY` · 集成基线 `2d8c66e13` · macOS arm64 · H4

**桌面命令面板现在明确显示「未提交」。** 草稿在本次会话中仍可编辑。预览不能创建新任务。[原评审](../stage-e/reviews/nlos-evaluation-20261213.md)收窄的 ROAD-D-001 结论保持不变。[规范 §24–25](../../design/06-架构设计总纲-v0.5.md)要求执行可由同一任务和回执核对。

## 01　从预览到任务的缺口

| 路径 | 受评实现的停止位置 | 当前处理 |
|---|---|---|
| 直接转后台 | 面板回调结束，未派发创建任务的命令。任务列表没有新增 ID | [面板绑定](../../../desktop/src/views/omnibar/palette-view.ts)禁用提交，按键同样受限。保留编辑和澄清 |
| 需要确认 | 可信界面只记确认决定，未将提案、授权和同一任务的真实派发关联。确认与取消均未产生任务 | 预览阶段不请求无执行入口的授权。示例额度明确标示，不当作可用预算 |
| 安装项选择 | 原例子预填固定标识，缺少实际安装也可能出现默认目标 | [编译器](../../../desktop/src/views/omnibar/intent-compiler.ts)按可用目录解析，区分编号 1 与 10。没有目标时保持未绑定，不虚构发布者或签名 |

仅接通已有任务的控制命令，无法补足新任务创建。下一步由宿主提供已安装入口、任务准入、授权绑定与 TaskId，再分别测试确认、取消、过期、断连和恢复。

## 02　谁可以看到目录和草稿

[入口](../../../desktop/src/main.ts)联合读取连接配置与宿主的工作站快照。主体、数据作用域、活动工作区、连接和代次匹配后才查询目录。每个迟回的列表都再次核对。切换用户清理显示内容和输入状态，旧的语音、模型回复或附件不得进入新用户草稿。锁定或挂起后，恢复由[宿主确认](../../../desktop/src/workstation-identity.ts)。个人凭证和防伪短语不来自公开投影。

异人复核发现两次真实返修。拒绝解锁时旧界面曾先进入活动态，打开面板能看到原草稿。修复后仍为锁定，快捷键无法打开。另一次，连接 A → B → A 时原连接读出的旧对象会被同值配置接纳。[本机壳](../../../desktop/src-tauri/src/ipc.rs)改为在锁内核对连接实例、会话代次、状态与工作区版本。同一主体换端点再换回、锁定后解锁均拒绝旧操作。配置只界定本地显示范围，每次控制请求仍走独立认证。

## 03　如何复验

```sh
npm --prefix desktop ci --ignore-scripts
npm --prefix desktop test
npm --prefix desktop run build
cargo test --locked --manifest-path desktop/src-tauri/Cargo.toml --features dev-fixture --no-fail-fast
cargo clippy --locked --manifest-path desktop/src-tauri/Cargo.toml --features dev-fixture --all-targets -- -D warnings
cargo fmt --manifest-path desktop/src-tauri/Cargo.toml --all -- --check
```

- 隔离集成树使用 Node 26.3.0、Rust 1.99.0。前端 11 个测试文件共 17 项通过，含[会话 78 条断言](../../../desktop/src/compositor/__tests__/workstation-identity.test.ts)、[面板 842 条断言](../../../desktop/src/views/omnibar/__tests__/omnibar-multimodal.test.ts)和原有工作站组合测试。构建通过。Vite 提示主包压缩前超过 500 kB。
- 桌面 Rust 套件 127 项通过，1 项依赖 CLI 的测试默认忽略。指定已构建的 `LLMOS_SYSTEM_CONTROL_CLI` 后单跑 `authenticated_read_side -- --include-ignored`，5 项均通过。格式及严格 Clippy 通过。桌面锁文件同步根仓已要求的 nix 0.32.0。
- [真实本机开发夹具](../../../desktop/src-tauri/tests/workstation_identity_side.rs)通过认证读健康状态，错配身份失败。基础 dev_server 缺少枚举源，任务和应用列表均返回 `NOT_FOUND`。另一个挂接枚举源的集成夹具才有真实正向分页结果。
- 用 Chromium 加载实际前端入口、模拟 Tauri 返回数据。复验了 15 组目录与生命周期场景及 7 组锁定、迟回与切换检查。错配、无宿主、归档和错误所有者均零列表查询。中英文窄屏及常规窗口检查覆盖预览状态。模拟调用不证明真实操作系统登录、现场可用性、读屏体验或原生安装运行。
