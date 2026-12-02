# P5-52　重档 · 时钟与可信恢复契约（2/3）

本部分定义了核心怎样记录时间采样、证明两次采样相隔多久，并区分运行、停止和未知。
在合成契约测试中，关机一周后重启和连续开机空闲一周都经过 604,800 秒。前者的已证运行时长为 0，后者为 604,800 秒。
请交叉审查时钟契约，并确认 ADR 0054 和 V2-199。本部分在草稿 PR #281 交付。[设计决定](../../docs/adr/0054-clock-evidence.md) · [规格与验收追踪](../../docs/traceability/P5-52.md)

## 契约及实测结果

| 检查 | 本机结果 |
| --- | --- |
| 域、采样与恢复 | 新增 10 种消息。Rust 从规范字节解出 checkpoint 和两端采样，用当前证据前缀和独立的合成来源核验恢复。替换 checkpoint 分支、证据前缀、终点观察者或移除受信来源均被拒绝。跨 boot 的合法样例通过显式映射恢复。同域的连续运行另有实例级凭据。[IDL](../../core/contracts/clock_evidence.proto) · [恢复与反例](../../core/crates/core-types/tests/clock_evidence.rs) |
| U1 与 U4 乙候选 A | 有可信名义值时使用名义值，仅给闭区间时对 Φ 取向下整数中点，覆盖接近 u64 上限的区间。共享缺口夹具从同一分支、同一历史前缀解出两段，在 u 取 1 至 4 的每个整数纳秒时分别得到 u 和 5−u。 |
| SYS21 与黄金向量 | `pnpm test:core-contracts` 通过。Rust、Python、TypeScript 各 23,557 项，其中合法 5,346 项、拒绝 18,211 项；官方 Protobuf 通过 960 项。新增长期冻结的合法向量 39 项、非法 54 项。既有 65 个核状态前缀经两种编码、两种非 Rust 语言往返后，260 份恢复及续算通过。 |
| 终端入口（I02） | 在首块和完整对象入口提交 10 种内部类型，声明、长度、摘要和规范字节均匹配。三个实现共拒收 60/60 次，合法终端对象的正对照接受 6/6 次。另保留 513 次新时钟向量探针的逐请求输入、响应与期望。[验收入口](../../core/contracts/verify.py) |
| 兼容与生成 | `python core/contracts/generate.py --check` 报告 0 个过期文件。`python core/contracts/check_compat.py --ref origin/main` 报告 0 项违规，265 个消息（其中 48 个 superseded）、97 个枚举。现有 `p5-49/` 的 17 份 IDL 和四组黄金前缀与起点 main 一致，沿用该基线。原有合法 921、非法 1,403、入口 63、Unicode 18 个向量全部保留。[基线说明](../../core/contracts/baselines/README.md) |
| 工程检查 | `core-types` 全包测试、全部 targets 的 Clippy（警告视为错误）、工作区 Rust 格式检查通过。Node lint、typecheck、628 个根单测和命名管道传输测试通过。契约 Ruff、严格 mypy（23 个文件）、pytest（14 项）通过。首次 mypy 报 3 处夹具字典类型错误，补上类型标注后复验通过，原始失败日志随证据保留。 |

基线与交付前普通 fetch 均为 `817e89ef287e7c7f9dbd1bd11a2f4502fc6c6894`，代码验收提交为 `9768cfa69159e8e03238149b1029a5f06ceb2fe2`。核对当时全部 9 个开放 PR，#279、#282 分别使用 V2-197、V2-198，ADR 0054 与 V2-199 由本部分使用。model-adapter 目录内的 5 个变更文件已逐一与仓库生成器输出比对；与 #242 的 30 个变更文件交集为空。依赖清单未新增条目。

私有证据路径为 `P5-52/SYS21/clock-9768cfa6.zip`，SHA-256 为 `fc60de07e6cf8d009b6c946ccc9366779467c985fe9aa75fe56c6cd1a8b5906c`。归档包含逐请求记录、官方 Protobuf 产物、恢复检查的原始状态、失败及复验日志和逐文件哈希，已从证据提交 `5430f970e2c048af450e4ae2b414e83ed0942077` 读回并逐字节核对。[原始证据](https://github.com/nanake-lab/nemu-evidence/blob/5430f970e2c048af450e4ae2b414e83ed0942077/P5-52/SYS21/clock-9768cfa6.zip)

## 验证边界与后继

- 本机出现其他编译负载。全 Rust 工作区 Clippy 与测试（含 core-store）、Node 契约包覆盖率与构建、四个 Python 消费项目的整套检查在本机为 `not_run`。仓库现行范围脚本已选中托管 Ubuntu 的对应作业，CI 结论留待审查时核对。[PR 检查](https://github.com/nanake-lab/nemu/pull/281/checks)
- 一周场景使用合成采样、映射和生命周期凭据。真实 Windows 关机重启、空闲一周、运行时恢复及 R/θ 不变性的产品级 SYS23、AC2-05 为 `not_run`，由 P5-53 接线验收。规律与区间估计器归数值后继，P5-52 的处理/提交身份与原子发布归 3/3。[时钟设计与分工](../DESIGN-CLOCK-01/REPORT.md)

---

# P5-52　重档 · 初始根的 SYS21 契约验收（1/3）

本次定义了新存储的第一份状态。排练从空历史开始，正式人生的诞生记录把照料者给的名字与签署的原版 genesis 一起记入首条历史。
这为 P5-53 和 HOST-01 接通第一条真实消息提供了初始状态契约。
请复审重新冻结的基线，并确认 ADR 0049 与差异登记 V2-191。

## 本次交付

四个独立类型分别表示 H/L/U 的空前缀、实际接通的阶段、诞生名字记录和首次发布清单。Rust 提供接收存储与阶段的核对函数，以及向受信验签器提交清单原件和签名字节的入口。终端在上传首块及接收完整对象时均拒收四类权威对象。使用 V2、V3 genesis 的生产者保留原标签。未新增运行时依赖或可调数值，既有人为档位沿用版本化资源。[ADR 0049](../../docs/adr/0049-lineage-initial-publication.md) · [IDL](../../core/contracts/initial_publication.proto) · [规格条款与测试](../../docs/traceability/P5-52.md)

## #244 合并后的重新冻结（2026-11-23）

本次以 `6734adc2bfe8b145e8062a2fc669dd2024dd2ba6` 为 `main` 基线。原基线 `30676228` 之后有三项变更，分别是 CI 分组、#244 的正式语义边界、执行者不等待的仓库规则。已核实 #244 的合并提交 `1e39fa9a` 是新基线的祖先。本地用 merge 接入，以下契约复验对应 `fa48695091995ac9950879cc75d988a07074b5a6`。

| 核对项 | 新基线下的结果 |
| --- | --- |
| 生成物及兼容基线 | `generate.py --check` 报告 0 个过期文件。15 份基线 IDL 与 `main` 的 Git blob 逐字节一致。保留 856 个合法、1,205 个非法、63 个入口、18 个 Unicode 向量，追加原 PR 的 16 个合法、152 个非法向量。四组黄金文件均已逐字节核对新主线前缀和原 PR 追加部分。 |
| SYS21 | `pnpm test:core-contracts` 通过。Rust、Python、TypeScript 各通过 22,000 例（4,901 个合法、17,099 个拒绝），官方 Protobuf 通过 872 个传输向量。65 个状态前缀经两种语言和两种编码往返，260 份结果均通过恢复与续算。四个初始发布标签在首块和完整对象入口均拒收，三端共 24/24，正对照 6/6。 |
| 兼容与编号 | `python core/contracts/check_compat.py --ref origin/main` 通过，242 个消息（48 个标为 superseded）、91 个枚举、零违规。主线上的 #244 使用 ADR 0048 与 V2-190。交付前复核主线及其余开放 PR，ADR 0049 与 V2-191 仅由本 PR 占用。 |

`core-types` 全包测试、Clippy（全部 targets，警告视为错误）、Rust 格式检查均通过。TypeScript 的 lint、typecheck、620 项根测试与 354 项契约包测试通过。契约 Python 的 Ruff、严格 mypy、14 项 pytest 通过。IRL、drive、model-adapter 的相同三项检查通过，分别运行 28、21、1 项测试。

首次按最终夹具一次冻结时，严格比对发现草稿末尾 36 个非法向量的排列有变化。按原 PR 的两次夹具提交先后重跑同一冻结脚本，恢复全部原顺序，原逐项断言通过。两次离线安装缺少注册表元数据，随后按原锁文件完成供应链验证并复用缓存中的 239 个包。默认空白检查仍报告 `growth.proto:300` 的主线原有末尾空行，启用副本识别后通过。

私有原始证据为 `P5-52/SYS21/refreeze-p5-43-fa486950.zip`，SHA-256 为 `2ec45b99f82a35193ab3cc69c4b4ed1210356aa6c5aeec83995caf59a12d7bd3`，已从证据提交 `38cf35f2307bfeaaabe74a627dd698d949bd5b99` 读回并核对归档字节。[查看此次复验日志与测试产物](https://github.com/nanake-lab/nemu-evidence/blob/38cf35f2307bfeaaabe74a627dd698d949bd5b99/P5-52/SYS21/refreeze-p5-43-fa486950.zip)

## 原提交验收（#244 合入前）

2026 年 11 月 22–23 日在 Windows 本机使用合成夹具和临时存储。实现提交 `6b281c877837d8276d64e23abd9dc01077c8fe50`，冻结起点 `306762284e01241d2ce85a86d7ef44c46ad4ce8b`。最后的报告提交只增加验收与追踪文档。

| 检查 | 本次结果 |
| --- | --- |
| `python core/contracts/generate.py --check`，`check_compat.py --ref origin/main` | 三种语言的生成物均为当前版本。220 个消息、82 个枚举，兼容违规 0 项。与 main 的 14 份 IDL 均逐字节相同。原有 779 个合法、1,073 个非法、63 个上传入口及 18 个 Unicode 向量逐项保留。 |
| `pnpm test:core-contracts`（SYS21） | Rust、Python、TypeScript 各通过 20,218 例，其中合法 4,442、拒绝 15,776。官方 protoc 和 Protobuf 运行库验证了全部 795 个合法传输向量。新增 16 个合法、152 个非法冻结向量。另用与声明匹配的规范字节逐项检验，四个新标签 × 两个入口 × 三种语言共 24/24 次拒收，原有正对照 6/6 次接受。 |
| `cargo test -p core-types --locked` | 通过。覆盖错误存储、分支和实验谱系、实际阶段不匹配、V2 和 V3 两版原始清单、本机身份和会话、签名材料被替换及验签器拒绝。冷缓存、热缓存与无缓存路径对所有合法及非法向量结论一致。 |
| Rust 工作区 | `cargo fmt --all -- --check` 与全工作区 Clippy（所有 targets，警告视为错误）通过。全工作区测试分两步通过，先测除 core-store 外的包，再串行运行 core-store 的 69 项测试与 3 项文档测试。 |
| TypeScript | `pnpm lint`、`pnpm typecheck`、`pnpm build`、`pnpm test:transport` 通过。根单测 620 项、契约包 354 项通过。 |
| Python | 契约 Ruff、严格 mypy、pytest（14 项）通过。IRL、drive、model-adapter、voice-sidecar 的 Ruff、严格 mypy 和打包通过，pytest 分别通过 28、21、1、1 项。 |
| 文档与基线 | 新增相对链接逐项可解析。`git diff --check` 默认模式报告冻结副本 `growth.proto:300` 的末尾空行。逐字节比对确认它来自 main，按副本识别的检查通过。 |

实现提交触发的 PR 检查中，Ubuntu 作业通过。草稿条件使自托管 Windows 作业跳过，因此汇总门禁报失败。Windows 本机实测见上表。[Ubuntu 运行](https://github.com/nanake-lab/nemu/actions/runs/45038403656) · [草稿 Windows 运行](https://github.com/nanake-lab/nemu/actions/runs/45038403657)

**初次失败与处理。** 上传检查最初接受了新的空前缀标签，现已把四个标签加入三种语言的受保护类型，并给完整对象提供正确字节、长度与摘要重测。Rust 测试先有一次借用编译错误。修复后，缓存一致性测试又发现其检查入口漏调用新语义验证器，现已接入。单独复核还发现同一份诞生清单更换资源版本后可被接受，已按 ADR 0036 绑定原版清单的 schema 版本，并对 V2、V3 的独立和嵌套记录重测。上述失败输出均随复测结果归档。

原始日志、测试命令及逐文件摘要保存于私有证据仓库。归档 `P5-52/SYS21/initial-roots-windows.zip`，SHA-256 为 `b4e61d8c673f69223da44aead4f791f5ad270e3131dce25b5bff58ae9b2aa51d`，证据提交 `afc700ce7d4224d4d8e37c2967aa9f3f631a96b1`，已从该提交读回并比对归档字节。[打开证据归档](https://github.com/nanake-lab/nemu-evidence/blob/afc700ce7d4224d4d8e37c2967aa9f3f631a96b1/P5-52/SYS21/initial-roots-windows.zip)

## 待审查与后继

- **待批准**。本部分保持草稿。用户安排交叉审查后，确认 [ADR 0049](../../docs/adr/0049-lineage-initial-publication.md) 与 [V2-191](../../docs/traceability/diff-register.md)。
- **2/3 时钟恢复**。一周未开机后重启、开机长时间无输入两个场景，本次均为 `not_run`。后续先验证可信区间、客观经过时间、运行年龄与既有 R/θ 的契约。Windows 真实时钟及第一条消息由 P5-53、HOST-01 接线后验证。U4 乙候选 A 在 P5-52 内只表示时间事实、共享缺口及整数纳秒证据范围。区间估计器状态与规律实现由数值与存储后继接手。[已定方案与分工](../DESIGN-CLOCK-01/REPORT.md) · [候选 A](../MATH-RANGE-C-01/PRO-REPORT.md)
- **3/3 权威发布**。处理、提交时点、IRL → 已接受 z → A/M 的绑定及原子发布尚待交付。真实诞生、验签与封存、P5-53 空头提交和产品级 SYS17/SYS23 本次均为 `not_run`。[P5-52 追踪表](../../docs/traceability/P5-52.md)
