# P5-53 5/6　断开排练的「本步没有读事实」

**请求事实视图与绑定契约负责人明确一种可重放的表示**，让提交者和独立读者能在同一 `base_commit` 区分「本步没有发起事实查询」与「发起查询但无命中」。请给出该表示的规范字节、它与 `c_core_digest` 的关系，以及对已有绑定的验证办法。若已有适用约定，给出定义和一个可编码的正例即可。

基线为 `cab159f3`。断开排练先检查 Q 的七个阶段，再向输入提供方索取必填的 `FactProjection`。流水线仅在 IRL 已接通时将投影交给解释器，但无论是否接通都会校验投影、已提交前缀和摘要。[处理器](../../core/crates/core-runtime/src/handler.rs) · [流水线](../../core/crates/core-runtime/src/pipeline.rs) · [摘要校验](../../core/crates/core-runtime/src/validation.rs)

| 尝试的表示 | 核对结果 |
| --- | --- |
| 省略投影或省略状态 | 当前 Rust 输入必须携带投影；投影的 `status`、非空 `query_version` 和非空 `index_version` 都是必填。 |
| 零枚举或新枚举值 | CanonicalV1 拒绝 0 和 7。1 到 6 分别表示成功、无命中、索引落后、拒绝、对象缺失和预算耗尽。 |
| 空 `items` 或空查询列表 | 空结果仍带查询状态和版本。W19 按一次真实查询生成它；另一消息 `CognitiveInput.retrievals` 允许空列表，但事件绑定校验的是一份 `FactProjection` 的摘要。 |

[投影与绑定契约](../../core/contracts/state.proto) · [查询状态](../../core/contracts/base.proto) · [W19 查询入口](../../core/crates/fact-view/src/retrieval.rs) · [认知输入](../../core/contracts/cognition.proto)

请同时指出断开 IRL 时，既有 `ProposalBindingV2` 的 `accepted_z_digest` 和 `validation_snapshot` 分别绑定什么真实来源。现有测试使用预制绑定并把多个引用替换为 Ω.model。后续正对照需要可独立核验的验证快照，并覆盖 Ω 的六个实际引用、七根、payload 和 provenance；各角色单独省略时均须拒绝。[绑定时机的已有请求](P5-08-runtime-publication.md) · [测试构造](../../core/crates/core-runtime/tests/handler/support.rs)

若需要后继契约，可在投影侧区分查询是否发生，或在绑定侧显式记录本步采用的事实输入。前者须处理未查询时的版本字段，后者须定义新旧绑定的读写与摘要核验。具体选型交契约负责人审查。
