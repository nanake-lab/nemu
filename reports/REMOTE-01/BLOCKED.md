中档。本次阻塞涉及工作区新成员在 Cargo.lock 中的表示方式。

# REMOTE-01 1/2 锁文件验收

12-01 拆卡已解除传输对 D5 证明的依赖。当前需要决定的是原卡对锁文件的限制。Cargo 必须为新建的工作区成员登记包名、版本和依赖边。

在 core 下对 remote-text 运行 `cargo tree --offline -p remote-text --depth 1` 成功，解析出原锁文件已有的 core-types、serde、serde_json、sha2、tracing、ureq。ureq 3.5.0 关闭默认特性，采用既有的 rustls 与 socks-proxy。对比原锁文件，只有一个新增的 `[[package]]`，包名是本地成员 remote-text，版本 0.0.0。没有新增第三方包或改变已有版本。原卡明确规定新增任何 `[[package]]` 都须停止。

1. 允许仅新增本地 remote-text 自身的条目，继续逐项核对所有第三方包及版本。这样可在原定目录正常构建、测试并接入 CI。
2. 保持零新增条目，另定已有 crate 作为模块宿主。这样需要修改目录授权及 cargo 验收命令，现有调用方需要使用新的导入路径。

已提交服务商资源、schema 与进程职责差异登记。本地保留最小 crate 和 Cargo 自动生成的锁文件，待决定后接续。发送实现、回环验收和 Rust 检查待完成，真实服务冒烟归 2/2，状态为 not_run。
