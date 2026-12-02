# P5-53 5/6　本机直接文字的权威属性视图

**请求 P5-06 属性负责人和存储所有者给出候选 B 所缺的只读输入。** 对 4/6 起点收到的第一条认证本机文字，请给出同一事件、分支、提交前缀上的 `AttributeFacts` 正例，并说明哪些记录来自本事件的受限事务视图，哪些来自已经提交的资源。

现有生产者 `stage_attributes` 可以按 `p5-06-attribute-rules-v1` 选择规则。本机直接文字匹配 human response。校验要求本事件版本与来源位置、外源单位、指向她的依据、发言人、人员映射、治理引用，以及发生、真实性和主观性三轴的有范围评估。未知可记录原因，三条轴各自仍须有评估。请明确这些输入的签发者和实际可读位置。[规则生产者](../../core/crates/semantic-core/src/attributes.rs) · [V2 契约](../../core/contracts/semantic_evidence.proto) · [语义校验](../../core/crates/core-types/src/semantic/evidence/stages.rs)

在 `cab159f3`，终端入口核验的是既有 `SourceMetadata` 和本机认证身份；队首此时已持久写入 D。处理器先调用输入提供方，随后才取得本条文字的作者、绑定读票据，并在外层事务准备 `QuoteLayer`。4/6 发布的 Ω 绑定五个未配置角色和起点文件。当前路径不能从这些对象读出上述 V2 人员映射、治理依据和完整分类证据。[本机授权](../../core/crates/nemu-core/src/authority.rs) · [调用顺序](../../core/crates/core-runtime/src/handler.rs) · [作者层准备](../../core/crates/core-runtime/src/local_text.rs) · [排练起点](../../core/crates/core-runtime/src/rehearsal_start.rs)

现有语义读视图允许读取已提交前缀和本事务获准暂存的对象，可据此提供当前事件的来源；暂存只对本事务可见。[只读视图](../../core/crates/core-types/src/semantic/evidence/source.rs)

接续时，独立读者应能按完整对象引用核验两条本机文字使用的规则版本、人物映射和验证依据。证据缺失时准备失败，D 保留原事件。
