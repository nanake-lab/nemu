# IRL worker

宿主用 Python 3.12 启动 worker，并在启动前创建两条仅本机可达、按启动实例设置 ACL 的 Windows 字节模式命名管道。worker 是两条管道的客户端。

```powershell
python -m nemu_irl --core-pipe <核心管道名> --bridge-pipe <bridge管道名> --profile <IRL参数文件>
```

## 启动与调用

stdin 按顺序写入核心链路的 `IrlPipeAuth`、bridge 链路的 `IrlPipeAuth`、`IrlPipeBudget`，再写两个 `ObjectRef`，依次为 `irl_resource` 和 `irl_grant`。任一引用缺失、格式无效或远端授权与 profile 的 disclosure 原始字节引用不符，worker 在连接前退出。每个消息使用 4 字节小端长度加生成的 Protobuf 字节。启动帧上限为 64 KiB；随后使用宿主给出的 frame_bytes，以及每次调用的累计 object_bytes 和 output_bytes。结构检查沿用契约夹具的 4096 项、32 层上限。两端在各自管道上交换同一启动记录，worker 先写，核对会话、版本、链路和凭据之后才处理材料。宿主负责管道所有权、系统身份与授权核验。凭据只经 stdin 和管道传递。

profile 是 UTF-8 JSON 对象，例如：

```json
{"provider":"fixture","requested_model":"synthetic","parameters":"decode.json","disclosure":"disclosure.json"}
```

两个路径相对 profile 所在目录解析。使用文件原始字节的 SHA-256 和长度生成 raw-bytes-v1 引用。实际服务的 profile 和请求渲染属于 2/2。

一个进程按序处理调用。收到 IRL_DISPATCH 后，按 payload、facts、registry 顺序取件，先核对目标、借件、类型、规范编码、摘要、长度和注册表版本，再委派 payload 与 facts。子调用沿用 request_id 并使用 bridge 会话。核心取消已经委派的调用时，worker 转发取消并等待 bridge 的终态；取消生效后，迟到的成功帧不能再交回候选。未知结果不重试。越权操作、关联、格式或尺寸违规会关闭连接，stderr 只记录原因代码。等待模型不设截止时间。

成功的 IRL_CANDIDATE 携带原输出材料与图引用。截断、未发送、结果未知、服务故障按各自操作返回，改用原核心调用标识。解析失败只回 IRL_FAILURE；宿主保存实际输出和远端生产者记录。2/2 负责 bridge 与 Rust 对照。P5-19 的核心接线负责重算图、比对引用、组装候选和提交。

## 可重算的图

1. 按随包 P0-08 wire schema 校验 UTF-8 JSON。每个节点在唯一 sourceRefs 项的 `p0-08-0000#` 后逐字引用本次 UserText 或 UserUtterance 的字段 2，sourceSpan 输入为 [0,0]。区分大小写，不规范化 Unicode，搜索会计入重叠匹配。保留唯一匹配节点，记录半开 UTF-8 字节区间。全部缺失或歧义则返回失败。
2. graph.id 取 target.record_id，registry 取已核验的借件引用。第一遍解析 Ref 和 Act。mention 精确匹配 concept_id，actType 精确匹配 interaction_kinds。第二遍解析 Claim。predicateLabel 必须精确匹配允许报告原文的 stable 谓词。只接受 reported 模态、值等于已定位原文、time 为 null（正式时间未知）的陈述。角色名、目标节点 ID、种类、可选概念域和全部必选角色必须与注册表签名一致。只绑定第一遍已解析的目标。正、负极性分别映射为 true、false。未解析项略去。定位成功且没有可映射项时，规范图为空。
3. 节点保留 wire ID、表示版本、派生类型与受限的认识类型。来源含本次 RecordVersion 和字段 2 的定位。已解析节点标为 EXISTING。未声称转换、说话人或会话。按 V2-197，每个节点的 `producer` 取启动时的 `irl_resource`（`binding.environment.irl`），`validity` 取 `irl_grant`（本次生效的 IRL 授权对象）。远端授权引用按 `profiles/remote/irl.disclosure.json` 原始字节计算。宿主在任一值变化时重新拉起 worker，核心重算使用同一对引用。
4. 对 SemanticGraphV2 按生成的 CanonicalV1 编码（集合按契约排序）；ObjectRef 的版本取 "1"，长度为规范字节长度，摘要使用 echo.runtime.digest 的类型域。可重算输入、合成来源引用和预期字节在 [共享向量](tests/vectors/irl-map/) 中。全未定位的向量记录预期错误。

## 离线入口与检查

`interpret` 仍可接收注入的本地异步流，使用相同的解析与定位代码。其 RecordedCandidate 保留实际字节、来源、解析或失败状态。生产路径由 bridge 渲染提示词。

在本目录执行 `uv run ruff check .`、`uv run mypy --strict src tests`、`uv run pytest` 和 `uv build`。假宿主测试在 Windows 上创建真实的本机管道和 worker 子进程；其他系统跳过这一组，仍运行离线和向量测试。所有测试使用合成材料。
