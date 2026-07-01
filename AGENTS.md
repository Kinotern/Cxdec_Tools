# Agent Notes

本文件给后续 agent 快速了解 `cxdec-tools` 的结构和修改约束。当前工具主要用于恢复/导出 KiriKiri XP3 封包，重点适配 Magalumina 使用的 CX/HX/PackinOne 链路。

## Build And Check

- `cargo fmt`：提交前格式化 Rust 代码。
- `cargo test`：运行单元测试和集成到库里的解析/哈希测试。
- `cargo run -- recover <game_name> <hash_domain> <input_dir> <output_dir>`：完整恢复流程。
- `cargo run -- dump <game_name> <hash_domain> <input_dir> <output_dir>`：按当前可解析名称直接导出封包内容。
- 常用 hash domain 是 `xp3hnp`，但不要在代码里把它写死到通用逻辑。

## Project Layout

- `Cargo.toml` / `Cargo.lock`：Rust 包配置和依赖锁定。
- `build.rs`：构建时把 `src/bin/formats.json` 复制到目标 profile 目录，运行时可从可执行文件附近读取格式表。
- `README.md`：面向用户的简短说明。
- `report*.md`：逆向分析记录，不参与构建。
- `src/lib.rs`：库入口，导出 crypto、format、game、pipeline、process、struct 模块。
- `src/main.rs`：CLI 入口，解析 `recover`/`dump` 参数，初始化 tracing 日志。
- `src/pipeline.rs`：完整恢复流程编排。当前顺序是准备输入输出、挂载 XP3、收集 EXE startup TJS、TJS 字符串、SCN 字符串、普通文本、PBD 图层、TLGref 字符串，最后恢复剩余条目。
- `src/game.rs`：加载 `formats.json` 游戏方案，并转换成 CX 解密和 HX XP3 读取参数。
- `src/format.rs`：按文件头识别 XP3 条目类型，包括 TLG/TLGref/TLGqoi、图片、音频、TJS bytecode、PBD、PSB、脚本和纯文本。
- `src/bin/formats.json`：从 cxdec 方案整理出的游戏格式表。除非更新方案数据，不要手工改通用逻辑来绕过这里。

## Crypto Modules

- `src/crypto/cx_hash.rs`：PackinOne 文件名/目录名 hash。注意 `file_hash` 和 `path_hash` 是两套算法，文件名恢复不能误用目录 hash。
- `src/crypto/exe_resource.rs`：读取和解密 EXE 资源里的 `STARTUP.TJS`，使用资源 salt 和 ChaCha 派生流。
- `src/crypto/hxv4_compute.rs`：解析 HXv4 索引、名称表、过滤器参数和条目级解密辅助逻辑。
- `src/crypto/hxv4_shellcode.rs`：模拟 CX shellcode 的加解密核心，包括 TPM 控制块、随机数和条目过滤器。
- `src/crypto/mod.rs`：crypto 子模块导出。

## Struct Parsers

- `src/struct/xp3.rs`：XP3 索引、条目、segment、文件名映射和 HX 元数据绑定；也负责安全输出名清洗。
- `src/struct/tjs.rs`：TJS2 bytecode 解析，提取常量池字符串。
- `src/struct/pbd.rs`：PackinOne PBD 解析、解密、LZ4 解包和图层图片引用提取。
- `src/struct/psb.rs`：PSB 解析，读取对象、名称 trie 和字符串表。
- `src/struct/tlg.rs`：TLGref/TLGqoi 轻量解析，提取 QRef 目标和内嵌字符串。
- `src/struct/mod.rs`：struct 子模块导出。

## Process Stages

- `src/process/common.rs`：恢复上下文、XP3 挂载、名称提示注册、hash 索引、候选路径匹配、输出路径和安全清空输出目录。
- `src/process/dump.rs`：dump 模式实现，按当前可读的 archive path 输出文件。
- `src/process/tjs.rs`：扫描 TJS bytecode 和普通文本，从常量池、字符串字面量、文本 token 注册名称提示。
- `src/process/scn.rs`：解析场景列表和 SCN 常量池，生成 `.scn` 相关候选名。
- `src/process/pbd.rs`：从 PBD 图层数据推导同名或分层 TLG 图片候选。
- `src/process/tlg.rs`：从 TLGref/TLGqoi 中收集引用字符串并注册为名称提示。
- `src/process/script.rs`：KiriKiri 加密/压缩脚本文本的解码处理。
- `src/process/mod.rs`：`ProcessedFile` 结构和按文件类型分派的处理入口。

## Coding Conventions

- 所有函数前保留英文注释；新增函数也必须补英文注释。
- 代码和注释默认使用 ASCII。只有游戏原始文件名、字符串、路径示例等确实需要时才使用非 ASCII。
- 保持现有错误风格：CLI/流水线层通常返回 `Result<T, Box<dyn std::error::Error>>`，解析器内部可使用本地错误类型。
- 路径 hash 逻辑要非常谨慎：归一化 archive path 使用小写和 `/`；目录名通常带结尾 `/`；文件名 hash 只针对文件叶子名。
- 名称提示注册应保持确定性和去重，避免让同一个 hash 反复产生无意义候选。
- 新增恢复阶段时，应接入 `src/pipeline.rs` 的阶段日志，并在 `RecoveryContext` 里复用已有 hash/name 注册工具。
- 新增文件类型时，同时检查 `src/format.rs`、`src/process/mod.rs` 和需要的 `src/struct/*` 解析器是否都接上。
- 不要绕过 `prepare_output_dir` 的安全检查，也不要加入会清空输入目录或当前目录的逻辑。
- 修改解析器、hash 或候选名生成时，优先添加聚焦测试；测试放在对应模块的 `#[cfg(test)]` 区块里即可。
