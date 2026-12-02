# P5-53 4/6　断开阶段时的排练起点取值

**请求竹指定一套仅用于 REHEARSAL 的完整 θ 与 law 参数来源，并确认初始环境六个必填引用各自绑定的版本化内容。** 有现成资源时，给出路径、版本或固定提交即可。HOST-01 需要能在空排练库中首次发布的资源。首次清单把这些对象固定下来，同一库以后提交不同的初始清单会被拒绝。[ADR 0049](../../docs/adr/0049-lineage-initial-publication.md) · [首次发布实现](../../core/crates/core-store/src/initial.rs)

| 项目 | 在 main `817e89ef` 核实的来源和缺口 |
| --- | --- |
| x、R、Q 的阶段 | 空 R 对应空 `x.learned`，符合初始发布逐项核验的 R⁺ 坐标。初始 Q 可以关闭七个阶段，Ω 的 `implementations` 可以为空，`law_version` 可以缺省。[坐标和阶段核验](../../core/crates/core-store/src/initial.rs) · [环境契约](../../core/contracts/base.proto) |
| θ | F 夹具给出四通道 b = 0、g = 1、λ = 1/s。发布的 `ThetaSnapshotV2` 还须包含完整参数、其规范摘要和估计器状态。即使历史为空，初始方差来自 σ₀²，初始变化率来自 `max(change_prior, change_min)`。夹具没有 σ₀、方差先验权重、变点检测阈值等来源。[F 夹具](../../profiles/structural_fixture/fast/fixture.json) · [θ 契约](../../core/contracts/theta.proto) · [初值计算](../../core/crates/core-kernel/src/dynamics/types.rs) · [语义校验](../../core/crates/core-types/src/semantic/theta.rs) |
| law | R、θ 必须绑定同一份可解析的 `echo.law-version`。即使 Ω 没有登记 law，`LawVersion.parameters` 仍需要 `n0`、`w_teach` 等字段。结构夹具没有给出这两项。v2.0 §16 只列出其用途和校准归属。[law 契约](../../core/contracts/law.proto) · [规格 §16](../../docs/echo-core/echo-core-v2.0-first-principles.md) |
| Ω | `registry`、`irl`、`carrier`、`model`、`tokenizer`、`config` 都是必填 ObjectRef。请指出各角色应引用的资源，或确认排练专用的逐角色「未配置」资源表达。现有联测将它们指向同一段测试字节，两个 profile 的 schema 都只准空对象。[环境契约](../../core/contracts/base.proto) · [联测构造](../../core/crates/core-runtime/tests/handler/support.rs) · [结构 schema](../../profiles/structural_fixture/profile.schema.json) · [部署 schema](../../profiles/deployment/profile.schema.json) |

仓库另有 θ 的零事件编解码样例，标识为 `synthetic-storage-law`。其中四通道基线为 `[0.1, -0.2, 0.0, 0.3]`（联结、共情、好奇、成事），与本卡候选的四个零不符。它能作为编码核对的正例，直接复制则会改变本卡起点。[零事件样例](../../core/contracts/fixtures/theta-states.json) · [ADR 0029 的合成来源](../../docs/adr/0029-theta-estimator-storage.md)

竹可指定已有的完整、相容资源及需要复用的条目。这样可以直接按固定版本重建并核验清单。也可批准单独制定一份断开阶段专用的参数表及 Ω 引用表，逐项标明来源。这需要先复核新选的取值，之后才能冻结第一版资源。两种方式都只用于排练，F、G、C 接通后的资格单独核验。

已由 #282 审查决定。断开阶段的排练采用逐项指定的结构占位，完整取值和构造方法见[审查原文](https://github.com/nanake-lab/nemu/pull/282#issuecomment-7300860511)。
