# REMOTE-01 2/2：启用生产计量

仓库：GitHub `nanake-lab/nemu`。先完整读一遍 `AGENTS.md`。

**投入：** token 预算无上限，不要吝惜 token。该读的文件读全，该测的情况测全，证据给全。不要为了省 token 跳过步骤或简化验收。

- **线：** 交付线，中档。难度中。
- **分支：** 从最新 `origin/main` 新建 `task/REMOTE-01-meter`。开工前确认 REMOTE-01 1/2 已经合并。
- **目录：**
  - `core/crates/remote-text/`；
  - `profiles/remote/deepseek.json`、`profiles/remote/remote.schema.json`；
  - `docs/adr/0045-speak-think-wiring.md`：只在 D5 那一行下方追加修订说明，原文不改；
  - `docs/traceability/diff-register.md`（只追加）；
  - `reports/REMOTE-01/`；`tasks/requests/REMOTE-01-2of2.md`（本卡原文）。
- **不碰：** 契约、其他 crate。
- **预授权：** 目录内的实现层决定自己做，在 PR 描述里逐条写「决定 / 理由」。新增第三方包就停下，`Cargo.lock` 里不能出现新的第三方包。
- **不等待：** 做完写「请审查」就停下。
- **合并：** PR 标 `needs-user`，因为它修订已批准的 ADR 0045 D5，并登记差异。

## 背景

- 1/2 已经合并：传输、取消、密钥保护、回环验收都已完成，生产发送是关着的（`production_send_enabled: false`）。卡住的原因是 DeepSeek 没有公布托管服务会额外加多少 token，没法按 ADR 0045 D5 证明计量够保守（见 1/2 当时的 `BLOCKED.md`）。
- **用户 12-01 同意 D5 改用下面的读法，并要求按最简的方式做：**
  1. 我们发出去的部分，照旧用已证明的上界，即请求体的 UTF-8 字节数。
  2. 服务端额外加的部分只用一个数：实测值加余量。这个数写进 `deepseek.json` 的计量部分，附实测记录和余量理由，带版本号。回执里如实标明「服务端部分为实测，不是证明」。
  3. 每次调用后核对一次：`usage.prompt_tokens ≤ 我方上界 + 这个数`。超了就记成故障，这个计量版本停用，后续不再发送，直到资源更新换版。已经发出的那次照常记录，不回头改。
  4. 不做统计估计，也不做自动调整。
  5. ADR 0045 D5 原文是「没有可证实的上界，本轮结束」。这一条是 Claude 的实现决定，在本卡里追加修订，并登记差异：用户 12-01 同意。

## 要做的

1. **实测服务端额外的量。** 测试默认忽略，在用户电脑上、`DEEPSEEK_API_KEY` 存在时手动跑。
   - 用最小的请求：内容只用在固定修订 `tokenizer.json` 里确定为单个 token 的短字符串，按 1、2、4 条消息，有无 system 两种情况组合，每种跑 5 次，关闭 thinking。
   - 每次算一个数：服务端额外的量 = `usage.prompt_tokens` − 按固定修订的参考模板，在本地数出的准确 token 数（模板加的特殊标记各算 1 个，加上内容的 token）。怎么数写进报告，只用 1/2 已经核对过的 `tokenizer.json` 和模板，不加新包。
   - 记录每次的原始数字，看它跟消息条数、有无 system 有没有关系。
2. **定这个数。** 取实测的最大值，再加余量，写进 `deepseek.json` 的 `meter`：
   - `server_overhead_tokens`：这个数；
   - `server_overhead_basis: "measured"`，以及一句「服务端部分为实测，不是证明」；
   - 实测记录的摘要（各组合的最大值和次数），原始数据的证据仓库路径和 SHA-256；
   - 余量的理由：为什么是这个值。实测如果和消息条数相关，就按最多条数的情况取，并写明；
   - `meter.version` 换新版本号。
   这个数之后要改，只能由人改文件并换版，代码里不做自动调整。
3. **计量接口。**
   - `fits(请求体, max_tokens)` 改为：请求体字节数 + `server_overhead_tokens` + `max_tokens` ≤ `capacity`。
   - 结果结构里带上计量版本，供各条路线的回执引用。回执通过这个引用指向资源里的「实测，不是证明」标注，不新增契约字段。
4. **每次调用后的核对。**
   - 服务端回了 `usage.prompt_tokens` 时，检查它不大于「请求体字节数 + `server_overhead_tokens`」。
   - 超了：这一次照常把结果交给调用方，结局里加一个明确的标记（reason `meter_violation`），这次的结果照常记录，不回头改。同时本进程里这个计量版本立刻停用，之后的发送一律返回「未发送」，reason `meter_disabled`。
   - **跨重启：** 本 crate 不写任何文件。提供一个接口，让宿主在启动时把「已经在 H 里记过 `meter_violation` 的计量版本」交进来，这些版本照样停用。宿主从 H 里查这件事，归 P5-19 1/n 和之后接远端的卡。换了新版本的资源才能恢复发送。
   - 服务端没回 `usage` 时，不做这项核对，结局里照实写「未核对」。
5. **打开生产发送。** 以上都完成、计量版本有了实测依据之后，`production_send_enabled` 改为 `true`。
6. **ADR 与差异登记。**
   - 在 ADR 0045 表格 D5 那一行的下方追加一段修订说明：托管模型按以上 1–4 读；原文保留；写明「用户 12-01 同意」。
   - 第 26 行「服务端事后 usage 不足以单独证明上界」一句，在修订说明里注明：现在 usage 只用于事后核对，不当作证明。
   - 差异登记追加一条，写明出处：用户 12-01 同意。

## 验收

- **回环假服务：**
  - `fits` 的边界：刚好等于容量、超出 1；
  - 回包的 `prompt_tokens` 刚好等于上界、超出 1：超出时结局带 `meter_violation`，之后的发送返回 `meter_disabled`；
  - 宿主交进来的停用版本：发送返回 `meter_disabled`；换成新版本的资源后恢复；
  - 回包没有 `usage`：结局为「未核对」；
  - 生产开关打开以后，发往真实端点的请求不再被 1/2 的 `meter_unproven` 挡住。
- **真实服务：** 第 1 步的实测全部跑完；再跑 1/2 里标 `not_run` 的冒烟，记录结局、实返模型、用量和真实耗时，核对结果写进报告。不含密钥和原文的摘要放进 `nanake-lab/nemu-evidence` 的 `REMOTE-01/`。
- `cargo fmt --check`、`cargo clippy -p remote-text --all-targets -- -D warnings`、`cargo test -p remote-text` 都通过；Ubuntu CI 通过；`Cargo.lock` 里没有新的第三方包。

## 交付

开草稿 PR，标题 `feat(REMOTE-01 2/2): 启用生产计量`，标 `needs-user`。写 `reports/REMOTE-01/REPORT.md`，内容包括：实测数字、余量理由、D5 修订的原文。PR 描述开头白话三行。写「请审查」后停下。卡住就写 `BLOCKED.md`，然后停下。
