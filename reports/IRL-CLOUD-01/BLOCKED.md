中档（交付线，worker 进程边界）。状态：1/2 阻塞，草稿 PR 保留。

成功帧能送达模型文字，但仅凭这帧，worker 无法知道 bridge 实际发送了哪些请求字节，也无法还原服务端实际返回的元数据。完整事务绑定则只在核心。即使注册表为空、模型返回完全合法的结果，这两个缺口仍然存在。

## 已核验

基线为 `817e89ef`。在 Windows 上用 worker 自带的 `echo.runtime.decode_protobuf` 解码 `core/contracts/golden/legal.json` 的正例，再用 `encode_protobuf` 回编，字节相同。分别向解码后的帧加入下列字段再编码，结果如下。

| 正例 | 单独增加的字段 | 运行时结果 |
| --- | --- | --- |
| IRL_OUTPUT | sent_request，取自合法 IrlProducer 的 remote | ValueError: variant fields |
| IRL_OUTPUT | remote_status，值为完成 | ValueError: variant fields |
| IRL_FAILURE | output，取自合法 IRL_OUTPUT | ValueError: variant fields |

1. `core/contracts/irl_pipe.proto` 的操作 12 仅传 call 和 output。成功的 IrlRemoteAttempt 另需 format、sent_request 和 response。真实服务响应的 raw 与模型文本的 output 可不同。`core/crates/core-types/src/irl_pipe/provenance.rs` 的 receive_candidate 逐字段比对宿主独立记录，再分别核对实际请求、响应字节。即使模型两次给出一样的文字，实际请求也可能不同。
2. 解码 IRL_DISPATCH 得到 target、payload、facts、registry 和 schema_version。`core/contracts/state.proto` 的 SemanticCandidateV2 要求完整 ProposalBindingV2。ADR 0051 指定该绑定留在核心。IrlCandidateReturn 的 frame.graph 仅是 ObjectRef，现有卡文也没有约定怎样把 worker 算出的图字节交给核心核验。
3. IRL_FAILURE 正例携带原因。解析失败时，保留实际输出需要明确由谁持有这份材料、核心怎样按调用取回。把输出塞进失败帧会被拒绝。

## 已交付和待验收

`workers/irl/src/nemu_irl/worker.py` 抽出完整输出解析与原文定位，本地 interpret 已调用同一函数。Windows / Python 3.12.14 上，`uv run --locked ruff check .`、`uv run --locked mypy --strict src tests`、`uv run --locked pytest`（55 项通过）和 `uv build`（sdist、wheel）均通过。生产入口、两条管道、正式映射和 Windows 假宿主验收尚未完成。

## 需要决定

- **保留冻结 IDL，修订两端分工。** 请确认已有消息的发送顺序及关联方式，例如 bridge 在成功时另交现有 IrlProducer，worker 回传可验证的图材料，核心用私有 binding 组 SemanticCandidateV2。还需约定失败输出由谁保管。代价是调整 1/2、2/2 与核心接线的验收，并验证消息次序、关联和取消竞态。
- **保留派卡中的单帧交互。** 另派契约卡，以 ADR 审批并定义成功回执、图和失败输出如何传递，明确候选绑定的归属。代价是三端生成物、兼容性及后续接线重新核验。
