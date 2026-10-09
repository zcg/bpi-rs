# AGENTS.md

## 项目概览

`bpi-rs` 是面向 Rust 的 Bilibili API SDK，基于 `reqwest` 和 `tokio`。crate 使用 Rust 2024 edition，`rust-version = "1.88"`。

公共入口主要是：

- `BpiClient`：统一客户端和模块客户端入口。
- `BpiResult<T>` / `BpiError`：公共错误与结果类型。
- `ApiEnvelope<T>`：Bilibili JSON envelope。
- `BilibiliRequest`：`reqwest::RequestBuilder` 的发送/解码 helper。
- `Account` / `AccountProfile`：结构化登录态。

## API 快速查阅

需要查找某个 API 的调用方式时，**优先查阅 `docs/agent-api-index.md`**（由
`tools/gen_api_doc.py` 从源码自动提取生成）：按模块列出全部公开方法的
函数名、HTTP 方法、endpoint URL 与一句话用途，无需翻阅源码。
重新生成用 `python tools/gen_api_doc.py`。索引里标注 ⚠️来源存疑 的条目表示该
URL 来自跨文件常量兜底匹配，可能不准，以源码为准。
契约驱动的接口细节（风险分类、契约路径、Rust 模型）见 `docs/api-index.md`。

## 常用命令

默认验证应保持离线、稳定、无账号副作用。

```bash
cargo fmt --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo check --all-features
cargo test --all-features
cargo test --doc
cargo check --examples --all-features
cargo check --no-default-features --lib
```

Taskfile 入口：

```bash
task ci                 # 与 GitHub Actions CI 等价
task pre_commit         # CI 等价检查 + git diff whitespace 检查
task fmt_check
task lint_strict        # strict clippy
task test_offline       # cargo test --all-features --lib
task contract_test      # cargo test --all-features --test contract_runner
task check_feature_matrix
```

运行单个测试或模块测试：

```bash
cargo test --all-features <test_name> -- --test-threads=1 --nocapture
task test_video         # 也有 task test_<feature>，如 test_login、test_live 等
cargo test --no-default-features --features video video:: -- --test-threads=1 --nocapture
```

契约和 Probe 相关命令：

```bash
task probe_fields
task probe_sanitize_audit
task probe_contract_audit
task contract_test
task api_doc            # 生成 docs/api-index.md
```

示例：

```bash
cargo check --all-features --examples
BPI_RUN_EXAMPLE=1 cargo run --example module_clients
```

打包验证：

```bash
cargo package --allow-dirty
```

Windows/PowerShell 文档中的环境变量写法是 `$env:BPI_PROBE = "1"`；在 bash 中使用 `BPI_PROBE=1 cargo ...`。

## 高层架构

- `Cargo.toml` 用 feature 控制模块。默认 `full` 开启 activity、article、audio、bangumi、comment、creativecenter、danmaku、dynamic、live、login、manga、message、search、user、video 等模块。
- `src/lib.rs` 按 feature `cfg` 暴露模块，并 re-export `BpiClient`、`BpiError`、`BilibiliRequest`、`ApiEnvelope`、`BpiResult`、`Account`。
- `src/client.rs` 是核心客户端：构建 `reqwest::Client`、cookie jar、登录账号状态、默认 Bilibili headers、WBI key cache，并提供 `client.video()`、`client.login()` 等领域客户端入口。
- 各领域模块通常位于 `src/<module>/`：`client.rs` 放 endpoint 方法，`params.rs` 放类型化请求参数，其他文件放响应模型或子领域。endpoint 方法通常通过 `self.client.get/post(...)`、`.query(&params.query_pairs())`、必要时 WBI 签名，然后 `.send_bpi_payload("module.endpoint")` 返回业务 payload。
- `src/request.rs` 为 `RequestBuilder` 增加 Bilibili headers、日志和 `send_bpi_payload` / `send_bpi_optional_payload`。`src/response.rs` 处理 `ApiEnvelope<T>`、`data/result` alias 和 API code。`src/transport/` 负责发送请求、记录脱敏 metadata、保存响应 bytes。
- `src/err/` 维护 `BpiError`、错误码和语义判断。HTTP 响应模型解码失败时，`BpiError::response_body()` 可让调用方用临时模型恢复，但日志和 `Debug` 不输出原始响应。
- `src/session/` 处理账号和 Cookie；`src/sign/` 处理 WBI、bili ticket 等签名逻辑。
- `src/probe/` 与 `src/bin/bpi-probe.rs` 是接口探针、契约审计、脱敏审计、API 索引生成和批量运行工具。
- `tests/contracts/**` 存放已提交的接口契约和脱敏 fixture；`tests/contract_runner.rs` 统一检查契约结构、fixture code、敏感字段残留和注册 Rust 模型反序列化。
- `examples/` 放可编译示例；多数真实网络示例需要 `BPI_RUN_EXAMPLE=1` 才运行。
- 重要文档：`docs/development.md`、`docs/api-probe-development.md`、`docs/api-risk-classification.md`、`docs/api-index.md`、`docs/release-checklist.md`。

## 项目约定

- 对话、代码注释、提交信息使用中文；外部 API 字段、协议关键字、命令、路径、crate 名称保持原文。
- 不要提交 `account.toml`、Cookie、`SESSDATA`、`bili_jct`、`buvid3`、原始 Probe 输出或账号相关响应数据。
- fixture 必须脱敏，不能包含真实账号昵称、mid、手机号、邮箱、IP、Cookie、签名 URL 或私有消息内容。
- 默认测试必须离线、稳定，不依赖账号，也不能触发有副作用接口。
- 新增或迁移 API 前先按 `docs/api-risk-classification.md` 分类：`public-read`、`authenticated-read`、`private-read`、`mutating`、`spending`、`login-session`。
- `mutating`、`spending`、`login-session` 不能进入默认测试路径；相关 live 测试必须同时使用 `#[ignore]` 和显式环境变量门控。
- 原始 Probe 输出只放在 `target/bpi-probe-runs/...` 或 `target/bpi-contract-drafts/...`；可提交的只有审查过的契约和脱敏响应样例。
- 新接口优先挂到对应模块客户端，使用类型化参数，成功响应优先直接返回业务 payload。只有文档或真实响应证明字段可能缺失/为 `null` 时才使用 `Option<T>`。
- 给契约声明新的 `rust_model` 后，同步把模型加入 `src/probe/model.rs` 注册表，否则契约测试不能发现该模型字段类型漂移。
- `.githooks/pre-commit` 执行 `task pre_commit`。
- 跨会话、需要多次 agent 续做的长任务，用 `flightdeck/` 下的可见 Markdown 工作台记录进度；该目录已在 `.gitignore` 中（本地私有，不提交）。

## Flightdeck 工作台维护

开始或恢复仓库工作时，先读 `flightdeck/deck.md` 与 `flightdeck/knowledge/index.md`；
按相关目录摘要逐层进入所需知识，不预加载整个知识树。每个自有文档文件夹都保留 `index.md`，
说明范围、直属子文件用途与何时阅读，并链接子目录的索引；外部只读参考库保持原布局。
摘要不记录进度、当前结论、验证结果、日期或数量。Work 的 Goal、Status、Current、Next
及执行入口仍由 Work 页负责；Plan 管阶段顺序，Slice 管局部细节，Context 管稳定背景。
创建 Work 时在 References 引用适用 Knowledge 并说明用途；立即需要的资料放进 Next，
最多三个直接链接，不添加无关依赖。deck 保持 Knowledge 与 Work 索引入口。
新增、移动、重命名或删除文档时同步维护所在索引和受影响入链；移动前搜索全部工作台 Markdown，
包括 Work，而不只检查 Knowledge。正文、进度或验证结论更新不向父索引传播；只有用途范围改变才改摘要。
Focus 是 Open Work 的恢复优先级，可有多个；未聚焦的 Open Work 放 Other open work。
日常保存保留 Focus；明确搁置才移出。交付待确认仍为 Open，用户确认整个 Work 完成后才 Finished；
用户取消时为 Stopped。终态 Work 留在原位，历史摘要放 `flightdeck/work/index.md`，未知确认日期不推测。
新建工作台或完成升级验证后，在 deck 标题下写入实际加载的完整 Flightdeck 版本；普通保存与新建 Work 不刷新版本。
`flightdeck/` 仅作本地记录：`.gitignore` 包含 `/flightdeck/`；已有跟踪记录保留本地文件并从 Git 索引移除。
只维护工作台不代表执行 Work 下一步、提交、推送或发布。
