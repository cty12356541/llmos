# 两个可独立构建的参考应用

从仓库根目录运行。两个命令行程序的无参数模式均读取不带表头的 UTF-8 TSV，最多 1 MiB。输出最后一行为前面全部字节的 SHA-256。格式错误或记录重复时退出 2，标准输出为空。巡检应用另有带图片和修订的 [JSON 模式](#离线编辑带图报告)。

## 巡检报告

每行给出路线、检查项、状态和备注。同一路线下检查项唯一。状态取 `ok`、`issue` 或 `pending`。报告按路线汇总，再列出各检查项。

```sh
printf 'north\tgate\tissue\tloose hinge\nnorth\tmeter\tok\tstable\n' |
  cargo run --quiet --locked --manifest-path examples/ecosystem-apps/Cargo.toml -p field-survey-app
```

首行应为 `records=2 routes=1 ok=1 issue=1 pending=0`。

### 离线编辑带图报告

`field-survey-app --document-v1` 每次从标准输入接收一份已获授权的 JSON 快照。以下例子用模拟的指示灯图片生成第 3 版报告，重开后更新西区电表的复核结果，在第 4 版搜索“异常”，导出可直接打开或打印的中文 HTML。脚本将两版 JSON 和导出文件保存到新临时目录。保留 JSON 用于下次编辑。

首次执行前按下文预取应用依赖。准备好缓存后可断网运行。

```sh
python3 -B - <<'PY'
import base64, hashlib, json, pathlib, subprocess, tempfile

output = pathlib.Path(tempfile.mkdtemp(prefix="survey-"))
def run(action, data):
    args = ["cargo", "run", "--quiet", "--frozen", "--manifest-path",
            "examples/ecosystem-apps/Cargo.toml", "-p", "field-survey-app",
            "--", "--document-v1", action]
    return subprocess.check_output(args, input=json.dumps(data, ensure_ascii=False).encode())

png = ("iVBORw0KGgoAAAANSUhEUgAAALQAAABmBAMAAACQFaYlAAAAElBMVEURHiYmO0Pn6+vvQSdhUzYm"
       "SEMCwHrMAAAACXBIWXMAAAsTAAALEwEAmpwYAAAAZ0lEQVRo3u3ZsQmAMBCG0VshbqAruIIruP8q"
       "FiHFkUbhFIT3lX/x6guJ7bUCjUaj0eje2spa0Gg0Gt3nmHq6ou/Te2ogR2qsZwqNRqPRaDQa/Rfa"
       "EfwV7XGHRqPRFbRvCDQajUbXdwFPljIH6PTMewAAAABJRU5ErkJggg==")
photo = {"id": "IMG-26", "revision": 1,
         "sha256": hashlib.sha256(base64.b64decode(png)).hexdigest(), "png_base64": png}
report = {"version": 1, "report_id": "WX-107", "revision": 3, "records": [
    {"route": "东区", "checkpoint": "2 号柜", "status": "issue",
     "note": "红色告警灯常亮，已通知值班员核对告警记录。", "photo": photo},
    {"route": "西区", "checkpoint": "电表", "status": "pending", "note": "等待读数复核。"},
    {"route": "西区", "checkpoint": "门禁", "status": "ok", "note": "闭门器复位正常。"}
]}
source = output / "WX-107-v3.json"
source.write_bytes(run("create", report))
doc = json.loads(run("open", json.loads(source.read_bytes())))
edit = {"document": doc, "expected_revision": 3, "expected_sha256": doc["report_sha256"],
        "route": "西区", "checkpoint": "电表", "status": "ok", "note": "读数与台账一致。"}
updated = output / "WX-107-v4.json"
updated.write_bytes(run("edit", edit))
current = json.loads(updated.read_bytes())
print(run("search", {"document": current, "query": "异常"}).decode())
html = output / "WX-107-v4.html"
html.write_bytes(run("export", current))
print(html)
PY
```

| 操作 | 输入与输出 |
|---|---|
| `create` | 按示例导入 `report`，保留编号、正修订号和输入顺序。返回含 `report` 和 `report_sha256` 的文档 |
| `open` | 校验文档、图片及各自摘要，返回可继续编辑的文档。重开程序生成的文档应逐字节一致 |
| `edit` | 校验原文档及期望修订号、摘要，按路线和检查项更新状态与备注。只增加一版，拒绝无变化、找不到检查项或版本溢出 |
| `search` | 在当前文档内按区分大小写的子串检索报告编号、路线、检查项、备注、中文状态或附件编号。结果含编号、修订和匹配记录，省略图片字节 |
| `export` | 校验文档后输出单文件 HTML。图片内嵌，文字转义，无脚本和网络请求 |

每次输入最多 1 MiB，文档为后续编辑预留 8 KiB。版本固定为 1。报告、记录和附件必须使用 JSON 对象，状态使用字符串。允许调整键的顺序，拒绝重复键、未知键和类型替换。未附图的记录省略 `photo`。报告、附件编号均为 1–64 个 ASCII 字母、数字、下划线或连字符。修订用正的 64 位无符号整数。每份报告含 1–256 条记录，沿用四列模式的状态与唯一性约束。路线、检查项、查询词各限 128 个 UTF-8 字节，备注限 1024 字节，均非空且无首尾空白、控制字符。

每项至多带一张图，全报告共 1–8 张，附件编号唯一。仅收标准 Base64 编码的静态 PNG，解码后的文件最多 256 KiB，宽高均不超过 2048 像素。应用逐行解码、检查调色板索引，并验证所有连续 IDAT 块恰好组成一条完整的 zlib 流，解压长度与图片扫描行一致。

附件摘要为原始 PNG 字节的 SHA-256。报告摘要覆盖输出中的 `report` 对象，含图片和修订。用 Python 对未重排字段的 `doc["report"]` 计算 `hashlib.sha256(json.dumps(doc["report"], ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()` 可独立核对。摘要均用小写十六进制。

程序仅变换输入快照，不打开用户路径或保存状态。无效请求退出 2，标准输出为空。摘要只能检出内容变化。宿主仍须核对权限、撤权和真实存储头，提交时按期望修订做原子比较与交换，并保管历史及回执。此例未验证签名安装、并发提交、跨报告搜索或跨设备同步。

## 知识索引

每行给出唯一 ID、标题和正文。ID 最长 128 字节。程序提取首句并按文档汇总标题和正文的词频，单词按连续字母和数字识别，统一小写。连续中文按同一词项处理。

```sh
printf 'a\tRust notes\tSafe data. More text.\nb\tSafety\tSafe tools.\n' |
  cargo run --quiet --locked --manifest-path examples/ecosystem-apps/Cargo.toml -p knowledge-observatory-app
```

首行应为 `documents=2 terms=8 tokens=9`。

## 在仓库外复验

首次预取两个工作区锁定的全平台依赖。随后验证脚本使用独立临时目录和空构建目录离线编译，核对应用输出、错误路径和两个[驱动](../ecosystem-drivers/)的测试。只复制交付包的清单与源码，应用临时工作区移除两个仓内工具并裁剪锁文件副本。脚本还会比较迁出前后 Cargo 实际解析的包名、版本和来源。

```sh
cargo fetch --locked --manifest-path examples/ecosystem-apps/Cargo.toml
cargo fetch --locked --manifest-path examples/ecosystem-drivers/Cargo.toml
python3 -B scripts/verify_ecosystem_isolated.py
```

## 仓内生命周期测试

[测试宿主](ecosystem-app-host/src/bin/)保管身份、安装、权限、预算和升级流程。它从已安装的种子读取巡检清单和知识来源，调用当前应用库，写入 Artifact，升级后重开并核对原报告。知识来源是本地测试数据，无需联网。两个宿主的 `--root` 参数各自需要独立的测试目录。

```sh
cargo test --locked --workspace --manifest-path examples/ecosystem-apps/Cargo.toml
cargo run --locked --manifest-path examples/ecosystem-apps/Cargo.toml --bin field-survey-host
cargo run --locked --manifest-path examples/ecosystem-apps/Cargo.toml --bin knowledge-observatory-host
python3 -B scripts/run_road_e001_upgrade_matrix.py
```

每份历史包树含可执行入口、后台服务、驱动桥、界面卡和两个只读种子。升级门核对 `sealed/` 下 8 个签名包和其他 8 份记录。历史包里的入口仍为测试载荷。当前程序的树外编译和运行不能证明旧二进制在新宿主上执行了同样的业务。

[基线封存器](n1-baseline-sealer/)和 [封存脚本](seal-n1-baseline.sh)仅用于生成基线。日常验收保留既有封存，禁止重新打包或签名。
