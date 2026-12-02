实现中档，改动集中在远端文字适配器；本机正式测量按重档保留逐次数据。

30 次真实调用中，服务端报告的输入用量每次都与固定参考模板的精确计数相同。新资源取实测最大差额 0，另留 4 token，已开启生产发送。两字冒烟在 816.223 ms 内完成。请复核 D5 修订和 V2-200。

## 六组实测

2026-12-01 在用户 Windows 主机上调用正式端点，实返模型均为 `deepseek-flash`。每组使用 1、2 或 4 条 user 消息，有 system 的组额外加一条 system。每条内容均为固定词表中相同的单 token 合成字符串，关闭 thinking，输出限 1 token。30 次均 HTTP 200、`finish_reason=length`。表中差额为各次 `usage.prompt_tokens` 减本地参考计数。逐次整数和重复序号见私有证据。

| user 条数 | 附加 system | 次数 | 请求字节 | 本地 token | 实返输入 token（每次） | 最大差额 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 无 | 5 | 130 | 5 | 5 | 0 |
| 1 | 有 | 5 | 162 | 7 | 7 | 0 |
| 2 | 无 | 5 | 160 | 7 | 7 | 0 |
| 2 | 有 | 5 | 192 | 9 | 9 | 0 |
| 4 | 无 | 5 | 220 | 11 | 11 | 0 |
| 4 | 有 | 5 | 252 | 13 | 13 | 0 |

固定官方修订为 `08c8657f02291e11b6f6b63e0e16014f8e748518`。分词器文件 SHA-256 为 `c90dfa01249db1be4245780a052ede752e1361c612ac6d08e2bdada7d599476b`，模板程序 SHA-256 为 `13231c592e958fb39e2af6001dae69d90e7a36b265702b9b390236fb387599e2`。[词表与合并规则](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/tokenizer.json) · [模板程序](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/encoding/encoding.py)

本地对六组分别按模板渲染并查固定词表。基础标记为 BOS、User、Assistant、结束思考，各占 1 token，ID 依次为 0、128803、128804、128822。每个合成内容为词表 ID 35。连续 user 消息在模板中合并，相邻内容之间有两个换行，按 BPE 合并为 ID 271，占 1 token。system 增加角色标记（128799）和一个内容 token。给定 user 条数 `n` 和 system 指示值 `s∈{0,1}`，精确参考计数是 `4 + n + (n−1) + 2s`。

这六组的差额没有随消息数或 system 改变。决定采用 4 token 人工余量，足以容纳一次与本语料基础包装等长的四个标记。计量资源把最大差额加余量合成一个运行值 `server_overhead_tokens=4`，版本为 `deepseek-flash-utf8-20261201-v1`。[服务商资源](../../profiles/remote/deepseek.json)

## 两字冒烟

同机向正式端点发送一个合成请求，启用新资源的正常发送路径。HTTP 200，结局 `COMPLETED`，实返 `deepseek-flash`、`finish_reason=stop`，收到两个汉字。请求 159 字节，输入预算 163 token，实返输入 10、输出 1、合计 11 token，输入缓存命中 0、未命中 10。核对结果为 `WithinBound`，输入用量也小于原卡要求对照的 159 字节数。发送至首字节 533.3374 ms，首字节至结束 282.8851 ms，总计 816.2225 ms。

## D5 修订原文

> 托管文字模型按完整请求体的 UTF-8 字节数计我方上界，另加服务端实测差额的最大值与人工余量，再预留全部输出。服务端部分为实测，不是证明。每次有 `usage.prompt_tokens` 就事后核对输入上界，缺失则记未核对。超界保留本次回执，记录 `meter_violation` 并停用该计量版本，重启由宿主从 H 恢复停用版本。只由人换版，不做统计估计或自动调整。

用户 12-01 同意。D5 原行和后文关于 usage 的说明均保留。[ADR 0045](../../docs/adr/0045-speak-think-wiring.md) · [差异登记 V2-200](../../docs/traceability/diff-register.md)

## 实现与核验

| 条款 | 实现位置 | 核验 |
| --- | --- | --- |
| D5 预留输出，含服务端实测额 | `profile.rs` 验资源摘要与计量依据，以宽整数做加法；`transport.rs` 在托管发送前核对显式输出预留 | 容量刚好相等、超 1 和极大输出预留；无预留与总量超容在联网前返回 |
| D5 逐次核对并保留回执 | `meter.rs`、`receipt.rs`；每次回执带版本及核对状态 | 与上界相等、超 1、无 usage、异常回包中仍有可读 usage |
| I18，停用事实能由 H 恢复 | `restore_meter_violations` 追加宿主交入的历史版本；进程内共享，crate 不落盘 | 超界后重新加载同版仍不建连，启动注入后同版拒发，换版可发送 |
| 1/2 兼容与生产开关 | `profile.rs`、资源 schema | 旧版只可关闭生产；被测新版经过正式端点，生成成功回执 |

在 `core/` 运行 `cargo fmt --all -- --check`、`cargo clippy --locked -p remote-text --all-targets -- -D warnings` 和 `cargo test --locked -p remote-text` 通过。18 项自动测试通过，2 项正式端点测试默认忽略，均已单独手动运行。回环取消至返回实测 19.946 ms。资源通过 JSON Schema 检查。与 main 相比，Cargo.lock 无差异，新增第三方包为零。

既有回环传输测试及其 TCP 夹具同在 419 行的 `tests.rs`，保留共用夹具和传输用例的原位置。新增计量用例独立放在 `tests/meter.rs`，两项手动实测放在 `live_tests.rs`。

## 证据索引

| 私有文件 | 证据提交 | SHA-256 |
| --- | --- | --- |
| [REMOTE-01/meter-20261201/calibration.jsonl](https://github.com/nanake-lab/nemu-evidence/blob/6717f7e8f020b40529581accab74eaf94b50169b/REMOTE-01/meter-20261201/calibration.jsonl) | `6717f7e8f020b40529581accab74eaf94b50169b` | `225fb6040bb63c9be367d40034526d67914ad6fa424c55b77f6796482f2d8471` |
| [REMOTE-01/meter-20261201/smoke.json](https://github.com/nanake-lab/nemu-evidence/blob/6e3752450ab18fd9f48b7cd41cd95618257fc68b/REMOTE-01/meter-20261201/smoke.json) | `6e3752450ab18fd9f48b7cd41cd95618257fc68b` | `03517882177c13b58fceacc2d2673abe32dd9edf7c317392d7a04fdbd17a1d02` |

## 限制与后续接线

服务端部分为实测，不是证明。样本范围为本次模型、上述六组文本和关闭 thinking 的请求；余量没有统计置信含义。版本不自动调整。宿主在 H 中登记故障、启动时查询并交入停用版本，归 P5-19 及各路线接线。草稿交付时 Ubuntu CI 尚未确认，完整 Windows 工作流留待合并前按 AGENTS §6 核验。
