# P5-53 4/6　空排练库首次发布受阻

重档，阻塞的是 core-runtime 的首次权威发布。此次提交仅包含文档。

指定的 F 结构夹具只给出部分快状态参数。θ 估计器先验和完整 law 仍缺少可用于排练起点的来源。请竹指定相容的资源版本或批准排练专用取值，并确认初始 Ω 的必填引用。具体字段、可选方案及其代价见[资源请求](../../tasks/requests/P5-53-rehearsal-start-resources.md)。

| 已核验项目 | 结果 |
| --- | --- |
| 候选来源 | 读取基线 `817e89ef` 两个 profile 目录的全部 6 个 JSON。两个 `profile.json` 都是空对象，对应 schema 的 `maxProperties` 均为 0。F 夹具给出 7 个数值字段，另一个文件是 133 条速率运算参考向量。 |
| 契约对照 | 使用仓库生成的 Python CanonicalV1 编码器，完整 θ 参数样例编码为 479 字节，完整 law 参数样例编码为 200 字节。以各自正例为对照，每次只移除一个字段。θ 的 `sigma_prior`、`variance_weight`、`detector_threshold` 和 law 的 `n0`、`w_teach` 共五例，分别得到对应的 `missing required field`。这是来源缺口核对，SYS21 整体验收仍未运行。 |
| 4/6 验收 | `not_run`。没有可发布的完整资源。资源驱动的首次发布与独立读者比对、重开不重复发布、同资源重试、字节冲突保头、LIFE/EXPERIMENT 拒绝均待解锁。现有 1/4 的夹具结果不计入本部分。 |
| 本机与 CI | `cargo fmt --manifest-path core/Cargo.toml --all --check` 通过。生产入口、`start.json` 及其 schema 未交付。对应的生产路径检索、Clippy 与 core-runtime 测试未作交付验收。Ubuntu 的文档路径过滤不覆盖这些用例。 |

来源、字段清单、样例标识及五次拒绝的[原始核对记录](https://github.com/nanake-lab/nemu-evidence/blob/11ff97198a1e33cc8d03c5ec06bfb72d5fea9c27/P5-53/part-4/start-source-audit-817e89ef287e.json) SHA-256 为 `a2ebf876440ffe9e63fd5b24306990a502f16deed71b54cbe3e818d3c7c1160c`。本部分的进度见[规格对照](../../docs/traceability/P5-53.md)。
