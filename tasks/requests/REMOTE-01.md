# REMOTE-01：远端文字通道

仓库：GitHub `nanake-lab/nemu`。先完整读一遍 `AGENTS.md`。

**投入：** token 预算无上限，不要吝惜 token。该读的文件读全，该测的情况测全，证据给全。不要为了省 token 跳过步骤或简化验收。

- **线：** 交付线。中档：新 crate 不在重档清单里，也不碰契约和存储。难度中。
- **分支：** `task/REMOTE-01-remote-text`，从 `origin/main` 新建。
- **目录：**
  - 新建库 crate `core/crates/remote-text/`。`core/Cargo.toml` 的 members 是 `crates/*`，会自动纳入；需要时在 `[workspace.dependencies]` 里加一行。
  - 新建 `profiles/remote/deepseek.json` 和 `profiles/remote/remote.schema.json`。只写这两个文件；同目录下各用途自己的参数文件（IRL、说话、独处）由各自的卡建。
  - `docs/traceability/diff-register.md`：只追加一条，见第 8 步。
  - `tasks/requests/REMOTE-01.md`：放本卡原文。
- **不碰：** 契约 `.proto`、生成文件、其他 crate 的源码。别的 crate 需要改的，写到 `tasks/requests/REMOTE-01-<主题>.md`。
- **预授权：**
  - `core/Cargo.lock` 里已有 `ureq 3.5.0`（MIT OR Apache-2.0，目前经 `ort` 间接引入），可以把它作为本 crate 的直接依赖。特性集选得和锁文件里现有的一致。加完以后 `Cargo.lock` 只允许多出依赖边，不允许多出新的 `[[package]]`；只要多出新包就停下，写 `reports/REMOTE-01/BLOCKED.md`。
  - 目录内其他实现层的决定由你自己做，在 PR 描述里逐条写「决定 / 理由」。
- **不等待：** 做完写「请审查」就停下。
- **合并：** PR 标 `needs-user`。第 8 步的差异登记偏离了 `docs/ARCHITECTURE.md` 第 4 节的进程表，按 AGENTS 第 6 节由用户合并。

## 背景

- 用户 11-30 定：「第一次真的聊上」不等她的脑子。脑子做好之前，由 DeepSeek 替她听懂（IRL）和说出回答（模式 B），记忆和想法照样经过核心。独处念头按 ADR 0045 D1 也用 DeepSeek。
- 用户的约束：DeepSeek 只作为适配器挂在现有契约后面，不为它新增契约或专用结构，换脑子时只换适配器。
- 三条路要的是同一件事：把调用方已经组好的请求字节原样发给服务商，拿回原始响应，如实记下发生了什么。仓库里还没有生产用的远端客户端。`tools/cause-demo/chat.py` 是演示，可以当参考：端点 `https://api.deepseek.com/chat/completions`，模型 `deepseek-flash`，用 `thinking: {"type":"disabled"}` 关闭思考，密钥放在环境变量 `DEEPSEEK_API_KEY`。
- 本卡只做这条通道，不组请求内容，不解析业务结果，不写存储。请求怎么组、结果怎么解析、回执怎么写，由说话（P6-04）、理解（IRL-CLOUD-01）、独处（P5-39）各自负责。
- 为什么放进核心进程，而不放在 codex-bridge：ADR 0042、ADR 0045 D5 和 ADR 0046 都要求实发请求能逐字节重建，而 codex app-server 会给请求包上它自己的指令。另外，核心和 codex-bridge 之间没有说话用的管道契约，要新开就是新契约。

## 要做的

1. **服务商资源文件。** 新建 `profiles/remote/deepseek.json` 和 `profiles/remote/remote.schema.json`。文件带版本，用户能直接改。字段如下：
   - `version`、`provider`（取 `deepseek`）、`endpoint`、`requested_model`。`requested_model` 默认 `deepseek-flash`，出处 ADR 0045 D1。
   - 请求里固定不变的非内容参数，例如关闭 thinking 的写法、`stream: false`。
   - 存放密钥的环境变量名，默认 `DEEPSEEK_API_KEY`。
   - 第 3 步的工程超时，第 4 步的计量。
   - `sources`：你查过的官方文档地址和查阅日期。
   - 温度、最大输出这类影响她怎么说话、怎么理解的取值，不放在这里。它们属于各用途自己的参数资源。
   - 端点、参数名、关闭 thinking 的方式、上下文上限，一律以 DeepSeek 官方 API 文档为准。和演示不一致的，按文档写，并在 PR 里注明差异。
2. **发送接口。** 提供一个阻塞调用，由调用方决定在哪个线程上跑。
   - **输入：** 解析并核对过摘要的资源、调用方给的请求体字节、取消句柄。
   - **只加传输头：** `Content-Type` 和 `Authorization`。请求体字节一个都不改。
   - **发送前的边界检查。** 下面任何一条不满足，就直接返回「未发送」并给出原因：
     - 请求体是 UTF-8 JSON 对象；
     - `model` 等于资源里的 `requested_model`；
     - `stream` 为 false；
     - 不含 `tools`、`tool_choice`、`functions`。云端只说话、只写文字，不能代为行动，见 ADR 0045 §5 和 P6-04 卡面「只说话的适配器」。
   - **结果用一个结构返回。** 字段只在真的拿到时才有，拿不到就缺省，不用零值或占位顶替：
     - 结局：未发送（带本地原因）；已发出但没收到完整响应（结果未知）；完成；截断（服务端 `finish_reason` 表示长度用尽）；内容被拒；服务故障（HTTP 状态或 IO 错误）；已取消（区分发出前和发出后）。
     - 结局到 `RemoteAttemptStatus`（`core/contracts/speak_think.proto` 第 9–17 行）加 reason 字符串的对应关系，写成一张表放进 crate 文档。「结果未知」在这个枚举里没有单独的值，用 `SERVICE_FAULT` 加 reason `sent_unknown` 表示，并在表里写明。
     - 实发字节和它的 SHA-256。只有字节确实开始写出去了才填。
     - 原始响应字节和它的 SHA-256。没收全的，标成不完整，只保留实际收到的前缀。
     - 从原始响应里读出来的 `model`（实返模型）、`system_fingerprint`（服务方修订）、`finish_reason`、`usage`（原样保留 JSON 字节）。
     - 时间：发送开始、收到第一个字节、结束，三个单调时钟纳秒值，加上发送开始的墙钟时间。
     - HTTP 状态码。
   - **只支持非流式。** 说话要等整份要点核对完才能开口（P6-04 两步说话），理解要整份 JSON，独处念头要 D8 核对后才采纳，所以现在流式没有好处。这一条写进「决定 / 理由」。
3. **超时与取消。**
   - 等理解、等回答都没有截止时长（ADR 0051「等待理解没有截止时长」，ADR 0042 U6）。所以不设总时限。
   - 只设两个工程超时，用来判断连接已经断了：连接建立超时，以及从上一次收到字节起算的空闲超时。官方文档如果说明了非流式请求在排队时会持续发送空行或类似的保活内容，保活字节也算收到。默认值写进资源，每个值配一句理由，理由来自官方文档。空闲超时触发时，按「已发出但结果未知」处理。
   - 取消后 1 秒内返回「已取消」。之后即使服务端的响应晚到，也不能再交出去，因为迟到的成功不能撤销已经生效的取消（ADR 0051）。实现方式你定。可以把阻塞调用放在专用线程上，取消时丢弃它，保证晚到的结果被丢掉。
4. **计量（ADR 0045 D5：用经证实、可复现的保守上界计量完整请求）。**
   - 提供这些接口：`measure(请求体) -> 上界值`、`capacity`、`output_reserve(max_tokens)`、`fits(请求体, max_tokens)`，以及一个计量版本字符串。
   - **候选方法（Claude）：** 上界取请求体的 UTF-8 字节数。这个上界成立需要两个前提：
     - (a) 模型的 tokenizer 是字节级 BPE，每个 token 解码后至少 1 个字节；
     - (b) 服务端套聊天模板时给每条消息加的特殊 token 数，不超过这条消息在 JSON 里的包装字节数（例如 `{"role":"user","content":""}` 是 29 字节），并且服务端不另外注入内容，或者注入量有已公布的上限。
   - `capacity` 取官方公布的上下文上限，`output_reserve` 取 `max_tokens`，单位都是 token。
   - (a)、(b) 和上下文上限，各要找到官方依据（文档、公开的 tokenizer 文件或模板），把出处写进资源的 `meter.proof`，PR 描述里也写一遍。
   - 任何一项找不到依据，不要退回到估算：停下写 `BLOCKED.md`，写明缺什么、查过哪些地方，给出 2–3 个选项和各自的代价。
5. **密钥。**
   - 只在发送那一刻从资源指定的环境变量读，不缓存到别处。
   - 不进日志、不进返回结构、不进错误信息。`Debug` 输出要打码。
   - 发送前，在请求体字节里精确匹配密钥原值，命中就不发，结局为「未发送」，reason `key_in_body`。
   - 收到响应后、交出原始字节前，同样匹配一次。命中就不交出原文，结局为服务故障，reason `key_in_response`。
   - 这两条也满足 P5-39 卡面那条「持有密钥的适配层」验收，P5-39 会直接用本 crate。
6. **日志。** 用 `tracing`，只记标识、字节数、耗时和结局。请求体、响应和密钥都不记（AGENTS 第 5 节）。
7. **端点协议。** 生产资源只允许 `https`。测试资源可以用回环地址上的 `http`，但只限测试构建。
8. **差异登记。** 在 `docs/traceability/diff-register.md` 末尾追加一条，编号取 `origin/main` 和所有开着的 PR 都没用过的下一个 `V2-NN`。内容：过渡期的云端文字（模式 B 说话、IRL 远端后端、独处念头）由 nemu-core 进程内的 `remote-text` 发出，不经过 codex-bridge；codex-bridge 继续负责 Codex 的模式 C 起草和助手。依据：用户 11-30 的决定；ADR 0042、ADR 0045 D5、ADR 0046 对实发字节可重建的要求；核心和 codex-bridge 之间没有说话管道契约。这一条偏离了 ARCHITECTURE 第 4 节进程表中 codex-bridge 那一行，标「待用户确认，随本 PR 合并」。

## 验收

- **本地假服务。** 用标准库 `TcpListener` 在测试里起一个回环 HTTP 服务。每个用例写明它守的是哪一条：
  - 完成；截断；4xx 和 5xx 服务故障，原始响应保留；内容被拒（错误码和格式按官方文档写）；
  - 请求写完后连接被重置，结局为「结果未知」，并且实发字节和摘要已填；
  - 先连续收到保活空行、再收到响应，按「完成」处理；
  - 服务端一直不回、调用方取消：1 秒内返回「已取消」，之后晚到的响应不会交出去；
  - 请求体里有密钥：不发送；响应里回显了密钥：不交出原文；
  - 请求体带 `tools`，或者 `model` 和资源不一致：不发送；
  - 假服务实际收到的请求体，和调用方给的字节逐字节相同，SHA-256 一致。
- **计量。** `measure` 等于请求体字节数；`fits` 在边界上的几种情况；`meter.proof` 的每条依据都有出处。
- **真实服务冒烟。** 测试默认忽略。在用户电脑上、`DEEPSEEK_API_KEY` 存在时手动跑一次：发一个很小的请求，关闭 thinking，让它回两个字。记下结局、实返模型、`finish_reason`、`usage`，以及「发送 → 第一个字节 → 结束」的真实耗时。再核对 `usage.prompt_tokens` 不大于 `measure` 的值；这只是一致性检查，不算证明。不含密钥的结果摘要放进 `nanake-lab/nemu-evidence` 的 `REMOTE-01/`，PR 描述里写出数字。
- `cargo fmt --check`、`cargo clippy -p remote-text --all-targets -- -D warnings`、`cargo test -p remote-text` 都通过；Ubuntu CI 通过；Windows 检查按 AGENTS 第 6 节跑。
- `Cargo.lock` 的差异里没有新增的包。

## 交付

开草稿 PR，标题 `feat(REMOTE-01): 远端文字通道`，标 `needs-user`。PR 描述按代码卡格式写：开头白话三行，正文不超过十行，然后写「决定 / 理由」和第 4 步计量的依据。写「请审查」后停下。卡住就写 `BLOCKED.md`，然后停下。
