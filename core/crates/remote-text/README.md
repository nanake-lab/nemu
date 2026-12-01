# 远端文字传输

调用方用受信绑定中的 SHA-256 和资源原始字节构造 `Profile`，自行选择调用线程并把完整 JSON 字节交给阻塞的 `send`。取消句柄可跨线程使用。每次尝试独立建立连接。1/2 的资源版本只允许关闭生产发送，非回环目标在建连前结束。HTTP 只在单元测试构建中对回环 IP 地址开放。

传输只处理非流式响应。调用方可以设置或省略 thinking，传输层原样发送。说话在核对整份要点后开始，理解需要完整 JSON，独处念头在 D8 核对后采纳。每次读取套用资源的空闲超时，排队空行进入原始响应。请求不设总时限，不跟随重定向。

| 事实 | RemoteAttemptStatus（省略共同前缀 REMOTE_ATTEMPT_） | reason |
| --- | --- | --- |
| 生产发送关闭、请求格式或固定参数不符、含工具、密钥不可用或出现在体内、无法创建发送线程 | NOT_SENT | `meter_unproven`、`invalid_request`、`model_mismatch`、`stream_unsupported`、`tools_forbidden`、`key_unavailable`、`key_invalid`、`key_in_body`、`worker_unavailable` |
| 发送前取消 / 开始发送后取消 | CANCELLED | `cancelled_before_send` / `cancelled_after_send` |
| 已开始发送，断开或空闲超时，结果未知 | SERVICE_FAULT | `sent_unknown` |
| 收到超过资源 `max_response_bytes` 的实体字节，立即断开并保留限额内的前缀及摘要 | SERVICE_FAULT | `response_too_large` |
| 正常停止 / 长度用尽 | COMPLETED / TRUNCATED | `stop` / `length` |
| 提供方返回 `content_filter`，或返回 DeepSeek 文档列出的 HTTP 400 Content Exists Risk。[官方说明](https://api-docs.deepseek.com/guides/safety/) | CONTENT_REFUSED | `content_filter` 或 `content_exists_risk` |
| 建连失败、HTTP 错误、响应格式异常、其他终止原因或响应含密钥 | SERVICE_FAULT | `connection_failed`、`http_status`、`invalid_response`、`provider_error`、`provider_finish`、`key_in_response` |

`sent` 只统计传输层确认写出的应用载荷。若一次底层写入失败，无法确认的尾部不计入。响应保留 HTTP 解帧后的实体字节，包含空行、错误正文和可得的不完整前缀；收到空实体与未收到响应分别记录。摘要覆盖所留字节。密钥命中时抑制原文及派生字段。单调纳秒共享本进程的时间原点，墙钟取自开始写请求的时刻，首字节包括 HTTP 响应头。普通日志仅含状态、原因、字节数和耗时。

`measure` 返回 UTF-8 请求体字节数。`Profile::capacity` 与 `output_reserve` 以 token 为单位。`Profile::fits` 用本地字节计数和输出预留做边界检查。公开参考分词器和模板的依据见服务商资源；托管包装的上界和真实冒烟留给 2/2。
