# 用户态驱动与宿主计量

两个驱动仅直接引用同级的 [ecosystem-driver-kit](ecosystem-driver-kit/)。共享工具提供有界 JSON 编解码、版本协商、效果声明和崩溃后的幂等对账。依赖边界见 [ADR-0027 §2.4](../../docs/management/adrs/0027-stage-e-sabi-long-term-compatibility-and-store-governance.md#L151)。

| 组件 | 验证内容 |
|---|---|
| [MCP 桥](mcp-bridge-driver/) | JSON-RPC 2.0、标准输入输出分帧、握手、工具列表与调用、未知结果对账 |
| [OpenAI 兼容适配器](openai-compat-driver/) | 聊天请求与响应、SSE 分片聚合和用量数据 |
| [升级测试宿主](../../tests/stage_e_road_e001_upgrade_gate/src/metering.rs) | 检查流是否完整、用量拆分与溢出，执行五维预算约束和同键重放 |

在仓库根目录执行以下命令。首次离线验证前按[应用说明](../ecosystem-apps/README.md#在仓库外复验)预取各目标依赖。

```sh
cargo test --locked --workspace --manifest-path examples/ecosystem-drivers/Cargo.toml
python3 -B scripts/verify_ecosystem_isolated.py
python3 -B scripts/run_road_e001_upgrade_matrix.py --self-test
python3 -B scripts/run_road_e001_upgrade_matrix.py
```

`package/` 与 `package-v1.1.0/` 是历史包树。`sealed/` 下为相应冻结归档和认证记录。升级门使用合成的流式响应和实际本地预算账本，未验证外部服务商账单。
