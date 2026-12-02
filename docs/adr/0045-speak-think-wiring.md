# ADR 0045　说话与独处思考的接线决定

2026-11-20 · 交付线 · 提议，待交叉审查和用户批准。差异登记 V2-186。本文登记产品选择，给出关系类型映射 v1 的规范内容；运行时资源绑定、后继契约和联测另由实现卡交付。[接线盘点（#232 固定版本）](https://github.com/nanake-lab/nemu/blob/0e8c9c6e4dee50343364ef1a51e17f53330ca0a3/reports/PLAN-CAUSE-WIRE-01/REPORT.md)

## 1. 接线决定与出处

| 编号 | 决定 | 出处 |
| --- | --- | --- |
| D1 | 过渡期由 DeepSeek `deepseek-flash` 关闭 thinking 写念头，只接纳内部文字。下一关注、查询选择与行动选择仍由本地获准路径作出；本地路径不可用，相应能力暂停。研究线同时训练本地 Qwen3.5-4B，达到采用条件后换回。 | 2026-11-19 用户「嗯 第3条」及 11-20 对前三项的答复。[DESIGN-WIRE-01.md L11–14](../../tasks/requests/DESIGN-WIRE-01.md#L11-L14) [DESIGN-WIRE-01.md L22](../../tasks/requests/DESIGN-WIRE-01.md#L22) |
| D2 | 引用自己的念头时，只能选取能追溯到真实外部事件的内部产物。纯私下、无外根的念头留在内部，不进入给说话模型的材料。 | 用户 2026-11-20 对前三项的答复。[DESIGN-WIRE-01.md L22–24](../../tasks/requests/DESIGN-WIRE-01.md#L22-L24) |
| D3 | 缺记录提示提供 `none`（无提示）、`per_event`（逐件）、`general`（通用）三档，默认 `per_event`。提示说明本轮材料支持的缺口，只有完整范围确证时才能断言当时没有留下记录。 | 用户 2026-11-20 对前三项的答复；演示对照。[DESIGN-WIRE-01.md L23–24](../../tasks/requests/DESIGN-WIRE-01.md#L23-L24) [DEMO-CAUSE-02 L3–12](../../reports/DEMO-CAUSE-02/REPORT.md#L3-L12) [DEMO-CAUSE-03 L3–16](../../reports/DEMO-CAUSE-03/REPORT.md#L3-L16) |
| D4 | 模式 B 说话与独处思考一起做好再交付用户。工程可以分步联调，交付验收要连起两条路；沿用现有里程碑。 | 用户 2026-11-20「等「说话」和「想事」一起做好再交 钱3个按你推荐的来」。[DESIGN-WIRE-01.md L11–14](../../tasks/requests/DESIGN-WIRE-01.md#L11-L14) [DESIGN-WIRE-01.md L25](../../tasks/requests/DESIGN-WIRE-01.md#L25) |
| D5 | 用经证实、可复现的保守上界计量完整请求，代价是有时会少带一整包。当前模型及包装没有可证实的上界，本轮结束。 | **Claude 的实现决定**，由用户交其确定。[DESIGN-WIRE-01.md L13–14](../../tasks/requests/DESIGN-WIRE-01.md#L13-L14) [DESIGN-WIRE-01.md L26](../../tasks/requests/DESIGN-WIRE-01.md#L26) |
| D5 修订（托管模型） | 托管文字模型按完整请求体的 UTF-8 字节数计我方上界，另加服务端实测差额的最大值与人工余量，再预留全部输出。服务端部分为实测，不是证明。每次有 `usage.prompt_tokens` 就事后核对输入上界，缺失则记未核对。超界保留本次回执，记录 `meter_violation` 并停用该计量版本，重启由宿主从 H 恢复停用版本。只由人换版，不做统计估计或自动调整。 | 用户 12-01 同意，见 [REMOTE-01 2/2](../../tasks/requests/REMOTE-01-2of2.md)。 |
| D6 | 说话采用两步法。模型一次列出带类型、编号的 JSON 要点；代码核对引用、说话人和可见文字，再按原顺序拼接。没有第二次模型润色。 | DEMO-CAUSE-05 的两步方案与本卡决定。[DESIGN-WIRE-01.md L27](../../tasks/requests/DESIGN-WIRE-01.md#L27) [plan_speak.py L135–173](../../tools/cause-demo/plan_speak.py#L135-L173) [DEMO-CAUSE-05 L3–18](../../reports/DEMO-CAUSE-05/REPORT.md#L3-L18) |
| D7 | 自引提供 `loose` 和 `strict`，默认 `loose`。放宽档允许在有据的本人念头上换说法、加情绪色彩，不能新增举动或事件；严格档核对确实交付的本人原话。 | 用户 2026-11-18「能放宽」「这种有选择的地方都最好让人可以自主选择 我刚才写的是默认档」。[DESIGN-WIRE-01.md L28](../../tasks/requests/DESIGN-WIRE-01.md#L28) |
| D8 | 独处念头可以保留明确的猜测和想象。要挡住凭空声称有所感知，以及把无记录支持的事件说成已发生。保存模型实际返回的结果与采纳状态，不能把不合格文字作为她已接受的念头接续。 | 用户 2026-11-19「我同意你的倾向」；演示中无依据的事曾被下一轮复述。[DESIGN-WIRE-01.md L29](../../tasks/requests/DESIGN-WIRE-01.md#L29) [DEMO-THINK-01 L3–7](../../reports/DEMO-THINK-01/REPORT.md#L3-L7) |
| D9 | 对存在合理不同选择且影响体验的设置，提供用户可选档位，由用户确定默认值。记录本轮实际采用的设置以便重建。来源资格、授权及诚实验收仍是每一档的前提。 | 用户 2026-11-18 的设置决定，原话见 D7。[DESIGN-WIRE-01.md L28–30](../../tasks/requests/DESIGN-WIRE-01.md#L28-L30) |
| D10 | 说话风格以语气样例库为起点。先生成候选放在 `content/_candidates/`，由用户挑选并确认定稿。她日后的经历可以改变她的表达。 | 用户 2026-11-18 聊天原话「用语气样例库当起点」。[审查意见转录](https://github.com/nanake-lab/nemu/pull/233#issuecomment-7030048503) |

## 2. 与 ADR 0042 的关系

**U5 的过渡范围只涉及谁写内部文字。** ADR 0042 U5 把独处思考、后继和行动选择交给本地 A；ADR 0043 据此安排首版，ADR 0026 要求本地载体在 m 下选择。D1 调整其中的文字生产者。云端不取得选择权，也不取得核心提交权。若本地选择暂停，界面和回执分别表示云端文字生成与严格持续认知的实际状态。现有演示中 DeepSeek off 较本地未训练 4B 少编事件，但两者都有错误；因此保留 D8 的采纳检查。训练完成后，待本地载体、调制、抢占与接线通过既有验收，经审查、批准和载体迁移切回；历史回执保留当时的真实生产者。[ADR 0042 L184–195](../../docs/adr/0042-cause-projection.md#L184-L195) [ADR 0043 L23–36](../../docs/adr/0043-two-lines.md#L23-L36) [ADR 0026 L116–126](../../docs/adr/0026-continuous-cognition.md#L116-L126) [P5-echo-core.md L1656–1669](../../tasks/P5-echo-core.md#L1656-L1669) [DEMO-THINK-03 L24–35](../../reports/DEMO-THINK-03/REPORT.md#L24-L35)

**D2 落实现有外根资格。** 在本轮 H 前缀，先找已提交的内部记录及确切文字产物，再从该产物已采纳的来源/跨度和治理结果，沿 §3 已证实的原文依赖解析到真实外部事件的稳定身份和原始对象。核对同谱系、内容版本、外部事件属性、允许用途、完整引用与反向更正，并在发送前重查权限和有效性。仅因某条外部记录出现在输入清单、或两段文字谈同一主题，均不能证明这个念头有该外根。已知无根的可选材料整包排除；资格未决、必要端点丢失或前沿无法查全，整次投影不可得；基础材料确定不合格则本轮失败。有根的念头只证明她曾这样想过，念头叙述的事情仍要由原外部记录支持。无新增证据组，也不把纯内部念头另开例外。[cognition.proto L35–40](../../core/contracts/cognition.proto#L35-L40) [state.proto L47–55](../../core/contracts/state.proto#L47-L55) [records.proto L123–132](../../core/contracts/records.proto#L123-L132) [ADR 0042 L53–72](../../docs/adr/0042-cause-projection.md#L53-L72) [ADR 0042 L156–169](../../docs/adr/0042-cause-projection.md#L156-L169) [ADR 0026 L89–93](../../docs/adr/0026-continuous-cognition.md#L89-L93)

**U6 及组包次序继续生效。** 说话等待本次输入及有序前驱的有效处理完成，不设等待时长。材料固定为协议 P、实际投递的对话 D、来由 E、最新输入 o；基础材料装不下则不发，可选整包首次超容即止。D5 的上界包括格式指令、角色包装、引文、更正及输出预留；演示的字节估算和服务端事后 usage 均不足以单独证明上界。[ADR 0042 L28–34](../../docs/adr/0042-cause-projection.md#L28-L34) [ADR 0042 L78–94](../../docs/adr/0042-cause-projection.md#L78-L94) [ADR 0042 L156–159](../../docs/adr/0042-cause-projection.md#L156-L159) [cause_demo.rs L303–313](../../core/crates/task-layer/examples/cause_demo.rs#L303-L313)

**D10 的样例怎样进入请求。** 模式 B 在发给说话模型的协议 P 内单列标为「说话样例」的区段。这是对 ADR 0042 §2.1 协议内容的补充，只在组装模式 B 的出站 P 时载入独立的样例库资源；共用协议 p 和 genesis 仍遵守 [I28](../echo-core/echo-core-v2.0-first-principles.md#L542)。第一版使用用户确认的固定样例，不按 m 选样。D 只收实际投递的对话，E 只收有真实来源的材料；样例不进入 D 或 E，也没有可用于过去事件或本人念头自引的历史编号。将样例库版本、可取回的确切内容和呈现方式随请求绑定，把含标记的完整 P 纳入 D5 的上界计量。更换版本产生新绑定，旧绑定仍从原版本逐字节重建；样例不要求她终身模仿。[ADR 0042 的四段次序](0042-cause-projection.md#L78-L88) [ADR 0032 的起点原则](0032-presets-as-starting-points.md#L15-L20)

## 3. 关系类型映射 v1

绑定对象为记录类型、字段、当时生效的生产/治理版本、同前沿的两端身份与方向。下表保留盘点 Q2 的全部九组输入。**已核实**指所列字段和读法有契约或源码支持；**未核实**指尚不能从这些输入确定所述边，不作为正向授权。适配器应绑定本表版本及可取回资源；同一绑定重建相同请求。映射描述的是核心本地如何选材，运行端不得把普通对象图整体发送。[ADR 0042 L10](../../docs/adr/0042-cause-projection.md#L10) [ADR 0042 L51–66](../../docs/adr/0042-cause-projection.md#L51-L66) [ADR 0042 L113–124](../../docs/adr/0042-cause-projection.md#L113-L124)

`BodySource` 沿“引用者 → 来源”递归取原文。`Correction` 存“更正者 → 被更正者”，从已选原文反查全部更正、证伪、撤回及生效的权限关系。`Continuation` 只保留直接目标 ID。`LocalOnly` 用于身份、沿革或重放。`Unknown` 涉及已访问端点时整次不可得。单纯关联键不造边；同一目标同时有接续和正文依赖时，两种语义都保留。[closure.rs L8–59](../../core/crates/task-layer/src/cause_projection/closure.rs#L8-L59) [closure.rs L115–149](../../core/crates/task-layer/src/cause_projection/closure.rs#L115-L149) [ADR 0042 L57–66](../../docs/adr/0042-cause-projection.md#L57-L66)

| 盘点中的字段族 | v1 映射与核实边界 | 契约与实现位置 |
| --- | --- | --- |
| 1. 终端父记录与回复 | **已核实**：ingest_terminal 保存 TerminalEvent.parents 到 EventEnvelope.parents。session、stable_source_key 定位会话或重发；RPC 的 reply_to 是请求种类。**未核实**：普通 parents 的每一条是否是消息回复。用途不明为 Unknown；只有另有版本化、已记录的回复语义才取 Continuation。 | [terminal_ingress.proto L54–68](../../core/contracts/terminal_ingress.proto#L54-L68) [terminal_ingress.rs L47–68](../../core/crates/core-store/src/terminal_ingress.rs#L47-L68) [state.proto L9–24](../../core/contracts/state.proto#L9-L24) [dispatch.rs L15–25](../../core/crates/gateway/src/dispatch.rs#L15-L25) [terminal.proto L26–40](../../core/contracts/terminal.proto#L26-L40) |
| 2. 原文引用、来源及对象 | **已核实**：SourceMetadata.source_refs/source_span/derivation/epistemic_type 标明语义材料来路，FactItem.source_id/content 和 envelope.provenance/payload_ref 可定位对象。仅作解释来源或定位的链接为 LocalOnly。**未核实**：由这些通用字段直接认定两个 H 原记录正文互引。只有已记录语义证明明确引用/转述、端点和跨度均可核对时才取 BodySource；有记录间关系但语义不明则 Unknown。 | [state.proto L14–24](../../core/contracts/state.proto#L14-L24) [state.proto L28–55](../../core/contracts/state.proto#L28-L55) [source.rs L133–164](../../core/crates/fact-view/src/source.rs#L133-L164) |
| 3. 更正、撤回及派生链 | **已核实**：correction_of 与 UserRetraction.target_refs 逐端点形成 Correction；提交构建更正索引，事实视图解析事件/对象别名并传播撤回。FactItem.correction_chain 和 QueryItem.retracted 为结果线索，不能证明查全。需从前缀查回原记录及更正的更正，遵守撤回后的使用限制。 | [terminal_ingress.proto L60–68](../../core/contracts/terminal_ingress.proto#L60-L68) [terminal.proto L42–47](../../core/contracts/terminal.proto#L42-L47) [terminal.proto L266–274](../../core/contracts/terminal.proto#L266-L274) [transaction.rs L223–236](../../core/crates/core-store/src/transaction.rs#L223-L236) [source.rs L109–128](../../core/crates/fact-view/src/source.rs#L109-L128) [source.rs L180–225](../../core/crates/fact-view/src/source.rs#L180-L225) [retrieval.rs L319–333](../../core/crates/fact-view/src/retrieval.rs#L319-L333) |
| 4. 证伪与教导标注 | **已核实**：LieAnnotation.statement/contradicts 标识陈述和相斥事实，内核检查引用；TeachingAnnotation.event_id/speaker 标识教导事件与说话人。标注、提议、评估保留 LocalOnly。**未核实**：仅凭存在一条 LieAnnotation 即有允许对外使用的证伪记录。只有已接受治理产生了带确切目标的事实证伪，才按 Correction 反查。 | [records.proto L69–93](../../core/contracts/records.proto#L69-L93) [records.rs L137–164](../../core/crates/core-kernel/src/evidence/records.rs#L137-L164) [ADR 0042 L60–72](../../docs/adr/0042-cause-projection.md#L60-L72) |
| 5. 同件事、接触、证据组及合并 | **已核实**：same_as 是分组提示，EvidenceGroupV3.members/source_key 是证据同根，contact_id 连接同次接触报告，FastEffectRecord.basis/governance_refs 供 F 沿革核验。这些为 LocalOnly。**未核实**：任一分组键可独自证明槽已合并。只从已生效治理恢复传递成员，未决合并按不可得处理。 | [records.proto L96–105](../../core/contracts/records.proto#L96-L105) [law.proto L274–283](../../core/contracts/law.proto#L274-L283) [terminal.proto L63–79](../../core/contracts/terminal.proto#L63-L79) [law_state.proto L77–87](../../core/contracts/law_state.proto#L77-L87) [maintenance.rs L10–46](../../core/crates/core-kernel/src/fast/contribution/maintenance.rs#L10-L46) |
| 6. 重解释、语义图与提议来源 | **已核实**：ReinterpretationLink 的 event_id/new_record/prior_records、解释的 event_id/binding、Edge.from_node/to_node/relation、ConceptProposal(V2).source_refs、FastDriveProposal.source_node_refs 为 LocalOnly。节点间的边不是 H 记录间的引用；同事件的新解释仍指原事件。另有生效事实更正时走第 3/4 行。 | [records.proto L12–21](../../core/contracts/records.proto#L12-L21) [records.proto L108–120](../../core/contracts/records.proto#L108-L120) [state.proto L94–110](../../core/contracts/state.proto#L94-L110) [state.proto L148–180](../../core/contracts/state.proto#L148-L180) [state.proto L258–268](../../core/contracts/state.proto#L258-L268) [generated.rs L3088–3096](../../core/crates/core-types/src/generated.rs#L3088-L3096) [source.rs L141–161](../../core/crates/fact-view/src/source.rs#L141-L161) |
| 7. F、迁移、事务与账本 | **已核实**：interpretation_refs、theta_before、effects_before、law_version、迁移前后快照、staged_*、accepted_results、audit_refs 和 L 的事件/组引用均为 LocalOnly。先由有效作用找回原始来源；作用、状态或审计对象本身不递归入正文。 | [law_state.proto L77–96](../../core/contracts/law_state.proto#L77-L96) [state.proto L293–313](../../core/contracts/state.proto#L293-L313) [ledger.proto L21–40](../../core/contracts/ledger.proto#L21-L40) [ledger.proto L65–77](../../core/contracts/ledger.proto#L65-L77) [maintenance.rs L119–131](../../core/crates/core-kernel/src/fast/contribution/maintenance.rs#L119-L131) [ADR 0042 L57–70](../../docs/adr/0042-cause-projection.md#L57-L70) |
| 8. 认知活动、行动与投递 | **已核实**：材料 content/metadata、previous、result.input/products/queries、Q.latest_step、在途 origin_record、action_id/trial_id、plan.dependencies 和 output_id 用于绑定与接续，为 LocalOnly。活动前序不产生聊天 Continuation。**未核实**：一般读集或产品来源即构成正文引用；显式原文依赖另按第 2 行。 | [cognition.proto L36–79](../../core/contracts/cognition.proto#L36-L79) [cognition.proto L83–116](../../core/contracts/cognition.proto#L83-L116) [state.proto L20–24](../../core/contracts/state.proto#L20-L24) [terminal.proto L101–109](../../core/contracts/terminal.proto#L101-L109) [terminal.proto L350–369](../../core/contracts/terminal.proto#L350-L369) [cognition.rs L93–105](../../core/crates/core-types/src/semantic/cognition.rs#L93-L105) |
| 9. 权限变更与撤权 | **已核实**：permission_snapshot/source_validity_version/read_set 绑定权限及被读对象，为 LocalOnly。**未核实**：由快照单独产生针对某一原记录的撤权边。有目标、用途、生效前沿且已治理的禁用关系才按 Correction 和资格共同处理，不能从未查到撤权推定许可。 | [cognition.proto L23–32](../../core/contracts/cognition.proto#L23-L32) [ADR 0042 L60–72](../../docs/adr/0042-cause-projection.md#L60-L72) [ADR 0042 L156–159](../../docs/adr/0042-cause-projection.md#L156-L159) [retrieval.rs L114–122](../../core/crates/fact-view/src/retrieval.rs#L114-L122) [P5-echo-core.md L1684–1697](../../tasks/P5-echo-core.md#L1684-L1697) |

## 4. 念头写回 H 与说话人身份

1. **输入与返回。** 任务层从已提交 Q 构造 CognitiveInput，用 CognitionBinding 固定活动、步、请求、谱系分支、提交、Q 修订、前沿、权限与读集。当前 IDL 的 CognitiveResultAndReceipt.products 存内部产物，产品的 content 与 metadata 指向具体文字及来路；返回只是提议。云端文字要经过 D1、D8 检查；真实请求、失败或拒收的审计对象，与已接纳的念头分开绑定。[cognition.proto L17–40](../../core/contracts/cognition.proto#L17-L40) [cognition.proto L53–79](../../core/contracts/cognition.proto#L53-L79)
2. **原子写回。** 现有内部路径的目标是 InternalActivityRecord → InternalActivityCommit → CoreTransactionV3.internal_commit。可信核心校验 binding、已接受的解释与依赖后，在同一事务发布 H 和 Q；失效的迟返不覆盖新 Q，重放从已提交产物恢复，不再次请求模型。P5-37 提供类型，P5-38 接原子发布，P5-39 接调度。当前 V2 存储路径不能直接发布云端成功回执；§5 列明阻塞点。[cognition.proto L83–102](../../core/contracts/cognition.proto#L83-L102) [cognition.proto L134–163](../../core/contracts/cognition.proto#L134-L163) [cognition.rs L127–145](../../core/crates/core-types/src/semantic/cognition.rs#L127-L145) [transaction.rs L165–190](../../core/crates/core-store/src/transaction.rs#L165-L190) [P5-echo-core.md L1625–1642](../../tasks/P5-echo-core.md#L1625-L1642)
3. **归属与槽。** 位于已接受的 internal_commit 下、由 record_id 和特定 products[].content 标识的文字才有本人念头的身份。由核心的 m=0 来源治理决定它的 F 角色，再由 F 使用已有依据、新依据或内部支路。演示把文字追加到首个入选槽的做法不进入运行路径。[ADR 0035 L149–165](../../docs/adr/0035-law-definitions-d07-d09-d11.md#L149-L165) [think.py L64–76](../../tools/cause-demo/think.py#L64-L76)

| 要区分的对象 | 从现有 IDL 可以推出什么 |
| --- | --- |
| 本人曾想过 / 本人已说出口 | 内部记录中的产物与完成状态证明实际产生、采纳的那段文字。对外话语须把 OutputChunk 按 output_id/action_id、chunk_index 和原文字节与 SpeechDelivery 的 delivered_chunks、played_chars、status 对齐。只认实投范围；两者即使逐字相同也保留各自身份。past_reaction 标记、模型生成稿和模式 C 草稿均不足以证明曾经说出口。[cognition.proto L35–40](../../core/contracts/cognition.proto#L35-L40) [cognition.proto L65–89](../../core/contracts/cognition.proto#L65-L89) [terminal.proto L101–109](../../core/contracts/terminal.proto#L101-L109) [terminal.proto L136–146](../../core/contracts/terminal.proto#L136-L146) [terminal.proto L373–384](../../core/contracts/terminal.proto#L373-L384) |
| 用户 / 第三方 / 被引用的人 | UserText、UserUtterance 可识别输入种类，终端安装/会话可识别通道。原人的身份要由该来源受信的身份绑定及获准的原记录证明；人物转述另有 source_refs、source_span、epistemic_type 和已治理的语义角色。TeachingAnnotation.speaker 仅说明该条教导。用户转述第三方时，两人的身份分层保存；第三方谈她时仍是第三方的发言。通道、显示名、文字自称或模型返回的编号不能单独定作者。证据不足时不作本人自引。[terminal.proto L26–40](../../core/contracts/terminal.proto#L26-L40) [terminal_ingress.proto L33–40](../../core/contracts/terminal_ingress.proto#L33-L40) [state.proto L47–55](../../core/contracts/state.proto#L47-L55) [state.proto L59–83](../../core/contracts/state.proto#L59-L83) [records.proto L69–80](../../core/contracts/records.proto#L69-L80) |

**契约缺口。** 下表写明缺的语义；字段名称、编码和后继消息留给契约卡按只增不改原则设计。

| 缺什么 | 哪些已有字段不够、影响何处 |
| --- | --- |
| 云端内部文字的回执分支、实际服务模型及参数、非严格状态和获准输出种类 | 原结果强制绑定本地 modulation、model_hash/tokenizer_hash，成功或截断还要 carrier_receipt；permission_snapshot 只是引用。当前合同不能如实记录一个无法取得权重或 tokenizer 摘要的远端服务，也不能表达成功但只获准提交文字的云端来源。详见 §5。[cognition.proto L65–79](../../core/contracts/cognition.proto#L65-L79) [cognition.rs L59–91](../../core/crates/core-types/src/semantic/cognition.rs#L59-L91) |
| 原记录/产物到作者及引语层级的受信绑定（仅限现有来源无法唯一确定时） | InternalActivityRecord 的分支已足以标明内部产物；通用 UserText 无作者，设备和 session 不等于人，SourceMetadata 说明出处而不直接认证原说话者。须能绑定确切原记录、发言主体及可见引用区间。若已有受信资源可唯一还原，复用其引用。[state.proto L9–24](../../core/contracts/state.proto#L9-L24) [state.proto L47–55](../../core/contracts/state.proto#L47-L55) [terminal.proto L26–40](../../core/contracts/terminal.proto#L26-L40) [cognition.proto L83–89](../../core/contracts/cognition.proto#L83-L89) |
| 带类型的记录间端点、治理生效范围与完整性 | parents 不区分回复及正文引用；通用 source_refs 不标明外根经过何种关系；权限快照也不提供逐记录的撤权关系。缺可复核的关系种类、两端身份/内容版本、用途与生效前沿。绑定查询还应能证明在该前沿查全。见 §3 第 1、2、4、9 行。[state.proto L9–24](../../core/contracts/state.proto#L9-L24) [state.proto L28–55](../../core/contracts/state.proto#L28-L55) [cognition.proto L23–32](../../core/contracts/cognition.proto#L23-L32) |
| 部分投递的通道、原对象版本及精确范围（现有回执不能唯一换算时） | SpeechDelivery 的字符/块计数与组包器的字节半开区间单位不同；若依绑定的编码、通道和块文本即可还原则直接换算，否则缺可重建的呈现对象与边界，不能把未投递部分当成原话。[terminal.proto L101–109](../../core/contracts/terminal.proto#L101-L109) [terminal.proto L136–146](../../core/contracts/terminal.proto#L136-L146) [types.rs L86–100](../../core/crates/task-layer/src/cause_projection/types.rs#L86-L100) |

## 5. 云端念头的回执

每次尝试都要能回答下表的问题，包括正常、截断、取消、服务故障、内容被拒和发送前终止。未发送时记录本地原因；已经收到的文字区分实际输出与获准采纳范围。回执中的内容用受权限保护的不可变对象取回，普通日志只记标识、计数和耗时。[cognition.proto L10–14](../../core/contracts/cognition.proto#L10-L14) [ADR 0026 L148–154](../../docs/adr/0026-continuous-cognition.md#L148-L154)

| 回执项 | 必须能核对的事实 |
| --- | --- |
| 哪次调用 | activity_id、step_id、request_id、round_index、branch_id、base_commit、q_revision、snapshot_id、材料前沿。请求起止时刻属于执行计时；H 提交位置另记。[cognition.proto L17–32](../../core/contracts/cognition.proto#L17-L32) [cognition.proto L83–89](../../core/contracts/cognition.proto#L83-L89) |
| 谁写、按什么配置写 | 实际提供者、请求模型标识 `deepseek-flash`、服务实际返回的模型/可得版本、thinking 关闭、本次生效的生成参数与格式资源、映射和计量版本、容量及输出预留。不可取得的供应方版本或摘要如实标明；不能虚构本地权重、tokenizer、调制或严格载体证明。[DESIGN-WIRE-01.md L22](../../tasks/requests/DESIGN-WIRE-01.md#L22) [chat.py L82–94](../../tools/cause-demo/chat.py#L82-L94) [cognition.rs L59–75](../../core/crates/core-types/src/semantic/cognition.rs#L59-L75) |
| 输入了什么 | 可核验的输入摘要（摘要算法与值），加可取回的实际请求对象或足以重建实发字节的不可变材料、协议和编码引用；包括有序原记录 ID、版本、实际范围、更正、权限/读集和 D5 上界依据。只有哈希无法重建输入。[cognition.proto L23–32](../../core/contracts/cognition.proto#L23-L32) [cognition.proto L53–61](../../core/contracts/cognition.proto#L53-L61) [ADR 0042 L113–124](../../docs/adr/0042-cause-projection.md#L113-L124) |
| 返回了什么、采纳了什么 | 绑定实际返回的原文对象、模型终止原因、可得用量、成功/截断/取消/失败状态；记录 D8 检查及实际采纳、拒收或失效结果，关联已提交的内部产物。空响应、迟返或被拒的内容均不能计为完整后继。[cognition.proto L65–89](../../core/contracts/cognition.proto#L65-L89) [ADR 0026 L105–114](../../docs/adr/0026-continuous-cognition.md#L105-L114) |
| 哪些能力受限 | 绑定当时的权限快照、用途和授权范围：云端只写内部文字，无下一关注、查询、行动选择、工具执行、对外投递或写 H/Q 的权力。返回的越权结构不进入这些路径；next_focus / queries / action_plan 不接受云端赋值。另记本地选择是否可用及实际暂停原因，严格认知结论单独报告。[cognition.proto L27–32](../../core/contracts/cognition.proto#L27-L32) [cognition.proto L65–79](../../core/contracts/cognition.proto#L65-L79) [ADR 0026 L116–140](../../docs/adr/0026-continuous-cognition.md#L116-L140) |

## 6. 后果与取舍

| 黄金规则 17 的问题 | 本设计的回答 |
| --- | --- |
| 能不能不加？ | 复用 H、Q、既有来源闭包、投递回执与内部事务。沿用单一本地严格模式最省契约工作，但当前 4B 的念头质量尚有缺口；让云端同时选后继会扩大权限。只补云端文字的真实回执以及不足的身份/关系语义，能同时兑现 D1 和本地选择边界。 |
| 一个人会怎样？ | 人可以在独处时猜测以后会怎样，也能记得自己曾有过一个念头。与人交谈时，谁说了什么、当时想的是什么、事情后来有没有发生，可以分别说清。D2、D6–D8 保留这三个区别。 |
| 加了以后，有什么从此改不掉？ | 载体、设置和计量规则可按版本迁移；已发给服务方的原文、真正投递的话和已进入后续历史的想法不能靠换模型收回。保守上界会少带材料，也可能结束一轮；一起交付让用户晚些见到说话功能，但可首次就检验独处后再开口的完整体验。 |

原则对照：D2/D8 守住 P3、P10 的证据边界，D7/D9 对应 P6、P7，内部提交保留 P9 的核心写权。D1 扩展了非严格文字路线的用途，这项对本地调制的过渡例外单列在 V2-186；本地严格调制、行动权限及原有能力验收继续独立核验。[ADR 0039 L34–43](../../docs/adr/0039-echo-core-principles.md#L34-L43) [ADR 0039 L56–70](../../docs/adr/0039-echo-core-principles.md#L56-L70)

## 追加（2026-11-20）：D10 回到规格

用户在 2026-11-20 对两项建议答复「两份都按你的建议来」。其中第一项修订 D10 和 §2「D10 的样例怎样进入请求」的两处读法。[任务原文](../../tasks/requests/DOC-WIRE-FIX-01.md#用户决定)

- **生成与签字。** D10 的「由用户挑选」由以下流程取代。模式 A 按 m 生成中、英、日三种语言的语气样例，不经任何人挑选。候选库放在 `content/_candidates/`，用户在 P5-17 对整库签字后，才将其移入 `content/nemu/core/`。[v2.0 §9.7](../echo-core/echo-core-v2.0-first-principles.md#9-接口)、[ADR 0003 的 2026-10-19 追加](0003-speech-modes.md#追加2026-10-19adr-0009-的修订)、[ADR 0009](0009-echo-core-v2-first-principles.md#决定)、[P5-17 校准与签字](../../tasks/P5-echo-core.md#p5-17-genesis-校准你参与)
- **每次请求的选样。** §2 的「第一版使用用户确认的固定样例，不按 m 选样」由 J_text 的规则取代。模式 B 按固定度量取与当前 m 最近的 k 条同语言样例；m = 0 时取标为「中性」的样例。[ADR 0003 的 J_text、JT01 和 JT02](0003-speech-modes.md#模式-b云端投影代理实验)
- **请求里的位置和含义。** 样例仍只放在模式 B 出站协议 P 内，标为「说话样例」。它们不进入对话 D 或来由 E，没有可用于自引的历史编号。样例是表达的起点，她以后的经历可以改变她的说法。标记、样例正文和包装都计入 D5 的完整请求上界。
- **绑定与重放。** 每次请求在本地绑定样例库版本、可取回的确切内容、呈现方式，以及本次的 m（或可取回该值的不可变引用）、度量与选样规则各自的版本、k 和语言。按同一绑定重放，应选出相同顺序的样例（JT01）；样例库换版后，仍能按旧绑定逐字节重建当时的实发请求。
