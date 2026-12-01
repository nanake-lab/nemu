# IRL-CLOUD-01 1/2：理解 worker 的生产入口

仓库：GitHub `nanake-lab/nemu`。先完整读一遍 `AGENTS.md`，再按 `.agents/skills/echo-core-work/SKILL.md` 第 1 节读规格。

**投入：** token 预算无上限，不要吝惜 token。该读的文件读全，该测的情况测全，证据给全。不要为了省 token 跳过步骤或简化验收。

- **线：** 交付线。中档：只改 worker。难度高：照 ADR 0051 实现跨进程边界，需要交叉审查。
- **分支：** `task/IRL-CLOUD-01-worker`，从 `origin/main` 新建。
- **目录：** `workers/irl/src/`、`workers/irl/tests/`、`workers/irl/README.md`、`workers/irl/pyproject.toml`、`tasks/requests/IRL-CLOUD-01.md`（本卡原文）。
- **不碰：** `workers/irl/generated/`（契约卡的生成产物，正在由 P5-52 改）、契约、所有 Rust crate、`profiles/`。
- **预授权：**
  - 只用 Python 标准库和已锁定的依赖。Windows 命名管道用标准库打开，例如以 `open(r'\\.\pipe\<名字>', 'r+b', buffering=0)` 作客户端。不加 pywin32 等新包；标准库确实做不到时停下，写 `reports/IRL-CLOUD-01/BLOCKED.md`。
  - 目录内的实现层决定自己做，在 PR 描述里逐条写「决定 / 理由」。
- **不等待：** 做完写「请审查」就停下。2/2 另派。

## 背景

- 用户 11-22 定：过渡期 IRL（理解她听到的话）先用 DeepSeek，本地 4B 练好、测过后再换回。用户 11-30 加了约束：DeepSeek 只作为适配器，挂在 P5-49 已冻结的 IRL 契约后面，不新增契约，也不新增专用结构；换脑子时只换适配器。
- [ADR 0051](../../docs/adr/0051-irl-pipe-contract.md) 定了三段本机管道：核心 → worker（`IRL_CORE_WORKER`）、worker → bridge（`IRL_WORKER_BRIDGE`，远端）、worker → 本地 model-adapter（`IRL_WORKER_ADAPTER`）。契约在 `core/contracts/irl_pipe.proto`，Rust 侧的状态机和核验在 `core/crates/core-types/src/irl_pipe.rs` 与 `irl_pipe/provenance.rs`。
- `workers/irl/` 现在只是 P5-07 留下的离线库：`worker.py` 的 `interpret` 消费一个注入的本地推理流，没有生产入口，没有管道，也没有正式的 SemanticCandidateV2 / SemanticGraphV2 映射（见 `workers/irl/README.md`）。P5-50 已合并：模型照抄原文片段，位置由程序计算（`_bind_sources`）。
- 本卡只做 worker 这一端，让它成为一个能被宿主拉起、经管道接收派发、把材料委派给 bridge、把结果交回核心的进程。远端 bridge（Rust，跑在 nemu-core 进程内，用 REMOTE-01 的通道发请求）在 2/2。核心侧怎么派发、怎么采纳、怎么提交，在 P5-19 1/n。

## 定下的实现方向（Claude 已定，照做）

- **请求由 bridge 渲染，不由 worker 渲染。** `IrlDelegation.inputs` 只能是核心借出的原件（`provenance.rs` 要求每个 input 都在 `binding.read_set` 里），worker 不能自己写一段提示词交给 bridge。所以远端请求的提示词模板和 wire schema 由 bridge 的格式资源负责（2/2）。worker 在远端路径上的职责是：收派发 → 取件 → 委派 → 收模型输出 → 解析、定位、映射 → 交回候选。
- **委派只带需要外发的原件。** 远端模型看到的是本轮原文和获准的事实投影，所以 `inputs` 只放 payload 和 facts。注册表留在 worker 本地，只用于映射。这一条写进「决定 / 理由」。
- **两条管道上，worker 都是客户端。** 管道由宿主建，宿主把它们的名字作为命令行参数传进来（`--core-pipe`、`--bridge-pipe`）。启动凭据和预算经 stdin 传入：先是每条链路一个 `IrlPipeAuth`，然后是一个 `IrlPipeBudget`，都按 gateway 同款的 u32 小端长度前缀加 Protobuf 编码（`core/crates/gateway/src/framing.rs`）。凭据不出现在命令行参数、环境变量和日志里。
- **委派用的服务商字段从参数文件读。** `provider`、`requested_model`、`parameters`、`disclosure` 从命令行参数 `--profile <路径>` 指向的 IRL 参数文件读取。`parameters` 和 `disclosure` 的 `ObjectRef` 用 `nemu.storage.raw-bytes-v1` 类型，按文件原始字节算 SHA-256 和长度，规则同 `core-types/src/irl_pipe.rs` 的 `verify_raw`。真实的参数文件由 2/2 建；本卡测试用夹具文件。

## 要做的（含 12-01 用户决定）

1. **读懂边界。** 读 ADR 0048、ADR 0051、`core/contracts/irl_pipe.proto`，`core-types` 的 `irl_pipe.rs`、`irl_pipe/provenance.rs`、`tests/irl_pipe.rs`、`tests/semantic_evidence/irl_adoption.rs`，以及 `core/contracts/fixture_irl.py`、`semantic-core/src/irl.rs`、`irl_graph.rs`、`irl_tests.rs`。worker 发出的每一帧、每一个对象，形状都照这些测试和夹具里的正例写，不自创字段。
2. **入口。** 新增 `python -m nemu_irl`，参数为 `--core-pipe`、`--bridge-pipe`、`--profile`。
   - 启动时从 stdin 读取凭据帧和预算帧，然后连接两条管道，在每条管道上先发 `IrlPipeAuth`。
   - 认证失败、预算不合法、参数文件读不到，都以非零码退出，stderr 只写原因代码，不写材料内容。
   - 一个进程同时只处理一个调用。核心按事件顺序逐个派发，不需要并发。这一条写进「决定 / 理由」。
3. **核心链路上的调用。** 照 `PipeCall` 的方向和阶段规则在 Python 端实现对应的检查。帧超预算、会话或请求标识不符、方向不对，一律按协议回失败或断开，不猜测、不重试。
   - 收到 `IRL_DISPATCH` 后，对 payload、facts、registry 三个借件各发一次 `IRL_FETCH`，收 `IRL_MATERIAL`。
   - 用生成的 Python 运行时（`echo.runtime`）核对每个材料的类型标签、规范摘要和长度。
   - 处理 `IRL_CANCEL_REQUEST`：如果还没委派，直接回 `IRL_CANCEL_EFFECTIVE`；如果已经委派，先把取消转给 bridge，等 bridge 给出结局，再按结局回给核心。迟到的成功不能撤销已经生效的取消。
4. **bridge 链路上的委派。**
   - 构造 `IrlDelegation`：`link=IRL_WORKER_BRIDGE`；`parent` 为本次核心调用；`inputs` 为 payload 和 facts 两个原件（带数据）；`provider`、`requested_model`、`parameters`、`disclosure` 取自参数文件。
   - 收 bridge 的结局帧：`IRL_OUTPUT`、`IRL_TRUNCATED`、`IRL_NOT_SENT`、`IRL_SENT_UNKNOWN`、`IRL_FAILURE`，连同其中的 `remote_status`、`sent_request` 和输出材料。
   - 结局原样往核心那边带。没发出的，不能说成发出了；结果未知的，不能说成失败后重发。
5. **从模型输出到候选。**
   - 重构 `worker.py`：把「组提示词并消费本地流」（仅本地路径用）和「解析模型输出、按原文定位」（两条路径共用）拆开。原有测试保留并继续通过。
   - 远端路径解析 bridge 交来的输出文本：wire schema 校验、P5-50 的原文定位、JSON 深度和条目上限照旧。
   - **正式映射：** 把 wire 候选映射为 SemanticGraphV2。映射为确定的纯函数，规则写进 README，供核心逐字节重算。
     - 谓词、角色、值、模态和时间，只按借来的注册表和 `ClaimV2` 等正式操作数解析；注册表里没有的概念，只能提出治理申请（`ConceptProposalV2`），或者留作未解析。
     - 注册表为空，或者没有一项能解析时，交回合法的空图。空图是正常结果，不是错误。
   - 成功时以 IRL_CANDIDATE 交回：output 原样转回 bridge 给的模型文字，graph 为所算图的 ObjectRef。宿主按调用保管 bridge 的实际 IrlProducer。后续核心组装 IrlCandidateReturn，调用 receive_candidate，再用私有 binding 组 SemanticCandidateV2。核心从留存模型文字重算图，按字节比对。
6. **失败。** 其他结局按桥上实况返回；解析失败只回 IRL_FAILURE 和原因。宿主保管实际输出，核心按调用取用。原始异常文本不进日志。
7. **README。** 改写 `workers/irl/README.md`：说明生产入口、两条链路、启动参数和 stdin 帧，以及哪些属于 2/2 和 P5-19。

## 验收

- **Python 端假宿主测试。** 测试里用 Python 写两个假对端：假核心和假 bridge。用真实的 Windows 命名管道和真实的 worker 子进程跑下面的用例；Ubuntu 上没有命名管道，这组测试跳过，并且注明原因。
  - 正常：派发 → 三次取件 → 委派 → 输出 → 候选。核心收到的 IRL_CANDIDATE 帧能被生成的运行时解码；委派只带 payload 与 facts；output 与 bridge 给出的材料一致；graph 引用等于共享向量的期望。
  - 注册表为空：交回合法空图。
  - 截断、未发送、结果未知、服务故障：每种都对应正确的结局帧，并且没有生成候选。
  - 取消：委派前取消，以及委派后取消且 bridge 随后晚到成功。两种情况下核心都只收到已生效的取消。
  - 帧超预算、会话标识不符、凭据错误、方向错误：都被拒绝，没有任何材料外发。
  - 材料的摘要或长度被改动：拒绝。
- 原有 `workers/irl/tests` 全部通过。`uv run ruff check .`、`uv run mypy --strict src tests`、`uv run pytest` 通过，`uv build` 通过。
- `workers/irl/tests/vectors/irl-map/` 保存模型文字、源字段、注册表与期望图规范字节和摘要，覆盖空注册表、重复片段、无法定位及多字节字符。2/2 用同组向量对照 Rust。
- 跨语言联测（Rust 核心 ↔ Python worker ↔ Rust bridge）不在本卡，在 2/2。

## 交付

开草稿 PR，标题 `feat(IRL-CLOUD-01 1/2): 理解 worker 的生产入口`。PR 描述按代码卡格式写：开头白话三行，正文不超过十行，然后写拆分计划（1/2 worker、2/2 bridge 与跨语言联测）和「决定 / 理由」。写「请审查」后停下。卡住就写 `BLOCKED.md`，然后停下。
