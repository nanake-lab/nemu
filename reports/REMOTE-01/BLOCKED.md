中档实现卡，本次提交仅涉及任务原文和阻塞报告，按轻档检查。

# REMOTE-01 阻塞于完整请求的计量证明

DeepSeek 已公布当前模型、上下文容量和参考编码器。尚缺一项能决定请求是否可以发出的依据：对托管的纯文字、非流式调用，服务端最终交给模型的输入是否还有额外内容，以及最多会多出多少 token。按任务第 4 步和 [ADR 0045 D5](../../docs/adr/0045-speak-think-wiring.md)，目前无法发布以请求体 UTF-8 字节数为上界的计量版本。

## 核对结果（2026-11-30 UTC）

| 项目 | 查到的依据 | 能得出的结论 |
| --- | --- | --- |
| 模型和容量 | [DeepSeek 模型表](https://api-docs.deepseek.com/quick_start/pricing/) 将 `deepseek-flash` 映射到 DeepSeek-V4.1-Flash-1017，上下文标为 1M。[同版本模型配置](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/config.json) 中 `text_config.max_position_embeddings` 为 1,048,576。 | 1M 是官方 API 公布的上下文规格。 |
| (a) 正文分词 | 用 Python 标准库读取并解析[固定修订的 tokenizer.json](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/tokenizer.json)，原件 SHA-256 为 `c90dfa01249db1be4245780a052ede752e1361c612ac6d08e2bdada7d599476b`。normalizer 为空序列，预分词经过三次 Split 和 ByteLevel（不补前导空格），模型为 BPE，解码器为 ByteLevel。遍历普通词表和 added_tokens，最短条目的符号长度分别为 1 和 6。 | 对该发布物，普通正文从非空字节符号开始合并。这解释了正文 token 数的界限。 |
| (b) 聊天包装 | [同修订的参考模板](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash-1017/blob/08c8657f02291e11b6f6b63e0e16014f8e748518/encoding/README.md) 列出 BOS、角色、非思考模式的结束思考标记及轮次结束等标记。[协议转换实现](https://github.com/deepseek-ai/deepseek-recipe) 可复现本地编码。[API 的 token 说明](https://api-docs.deepseek.com/quick_start/token_usage/) 提供离线演示，实际计数取自响应。 | 已查资料没有承诺托管的纯文字请求只套用这一模板，也没有给出服务端额外注入的最大 token 数。即使基础模板的标记都能由 JSON 包装字节抵消，整个请求的界限仍缺这一项。 |

[Chat Completions 文档](https://api-docs.deepseek.com/api/create-chat-completion/) 与演示的端点、模型名和关闭 thinking 的参数一致。该端点还允许在消息中引用图像 URL 或已上传文件；短引用的字节数无法衡量所引用的内容。要为纯文字子集证明上界，发送与计量必须使用同一输入范围。即使限定为纯文字，上表 (b) 的服务端依据仍然缺失。

## 需要用户决定

1. 保留原验收，取得服务方对指定模型修订、纯文字参数范围及额外包装上限的书面或公开依据。若额外注入上界大于零，还须证明请求字节余量足以覆盖它。代价是这三条业务路线暂时无法靠本卡接通。
2. 拆成交付传输和启用生产计量两部分。先用回环假服务验收原字节传输、取消和密钥保护，生产发送继续关闭，待 D5 有依据后启用。代价是增加一次交付和验收，第一部分不能支持真实对话。

任务原文已入库。传输 crate、资源、差异登记与实现验收均待续；真实服务冒烟、Rust 检查和平台验收均为 `not_run`。本次没有发送模型请求，没有生成私有证据或改变依赖。
