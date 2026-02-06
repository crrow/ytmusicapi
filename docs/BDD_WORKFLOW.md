# BDD测试驱动的Endpoint开发工作流

本项目使用BDD（行为驱动开发）方法，通过自动化工具来实现YouTube Music API的所有endpoints。

## 📋 概览

- ✅ **已实现**: 10个endpoints
- ⏳ **待实现**: 35个endpoints
- 🎯 **总计**: 45个endpoints

## 🛠️ 核心工具

### 1. endpoint-generator
自动化代码生成工具，负责：
- 从Python ytmusicapi获取示例响应
- 使用typify生成Rust类型定义
- 自动集成到项目中

### 2. Cucumber BDD测试
使用Gherkin语法编写的行为测试，确保endpoints正确工作。

## 🚀 快速开始

### 前置准备

1. **设置环境变量**

创建 `.env` 文件：
```bash
cp .env.example .env
# 编辑 .env 文件，设置你的YouTube Music cookie
```

2. **安装Python依赖**
```bash
pip install ytmusicapi
```

### 工作流程

#### 方式1: 批量自动生成（推荐）

```bash
# 1. 查看待实现的endpoints
cargo run -p endpoint-generator -- list

# 2. 批量生成所有endpoints
cargo run -p endpoint-generator -- generate-all

# 3. 运行BDD测试验证
cargo test --test cucumber

# 4. 编译验证
cargo build
```

#### 方式2: 单个endpoint开发

```bash
# 1. 查看endpoint响应结构（可选）
cargo run -p endpoint-generator -- fetch get_artist -a "UCmMUZbaYdNH0bEd1PAlAqsA"

# 2. 生成Rust绑定
cargo run -p endpoint-generator -- generate get_artist -a "UCmMUZbaYdNH0bEd1PAlAqsA"

# 3. 运行测试
cargo test --test cucumber -- --tags @artist

# 4. 集成到CLI
# 编辑 crates/cmd/src/commands/call.rs 如需要
```

## 📁 项目结构

```
ytmusicapi/
├── tools/
│   └── endpoint-generator/     # 代码生成工具
│       ├── src/
│       │   ├── main.rs
│       │   ├── endpoint_config.rs  # 所有endpoints配置
│       │   ├── fetcher.rs          # 获取Python响应
│       │   ├── type_generator.rs   # 生成Rust类型
│       │   └── integrator.rs       # 集成到项目
│       └── README.md
├── tests/
│   ├── features/
│   │   └── endpoints.feature   # BDD测试场景
│   └── cucumber.rs             # Cucumber入口
├── crates/
│   └── ytmusicapi-types/
│       ├── src/
│       │   ├── endpoint.rs     # 自动生成的endpoints枚举
│       │   ├── artist.rs       # 自动生成的Artist类型
│       │   ├── album.rs        # 自动生成的Album类型
│       │   └── ...
│       └── build.rs            # 构建时代码生成
└── .env                        # 环境变量配置
```

## 🎯 BDD测试示例

在 `tests/features/endpoints.feature` 中：

```gherkin
功能: YouTube Music API Endpoints

  场景: 获取艺术家信息
    假如 我有一个有效的YTMusic客户端
    当 我调用endpoint "get_artist" with参数 "UCmMUZbaYdNH0bEd1PAlAqsA"
    那么 响应应该包含字段 "name"
    而且 响应应该包含字段 "channelId"

  场景大纲: 批量测试endpoints
    当 我调用endpoint "<endpoint>" with参数 "<args>"
    那么 响应应该是有效的JSON

    例子:
      | endpoint    | args                      |
      | get_artist  | UCmMUZbaYdNH0bEd1PAlAqsA |
      | get_album   | MPREb_9nqEki4ZDpp         |
      | get_song    | ZrOKjDZOtkA               |
```

## 🔧 endpoint-generator命令

### 列出待实现的endpoints
```bash
cargo run -p endpoint-generator -- list
```

输出:
```
=== 待实现的endpoints ===
  get_artist (Artist)
  get_album (Album)
  get_song (Song)
  ...
总计: 35 待实现, 0 已实现, 35 总数
```

### 获取endpoint响应示例
```bash
cargo run -p endpoint-generator -- fetch get_artist -a "UCmMUZbaYdNH0bEd1PAlAqsA"
```

### 生成单个endpoint
```bash
cargo run -p endpoint-generator -- generate get_artist -a "UCmMUZbaYdNH0bEd1PAlAqsA"
```

生成:
- `crates/ytmusicapi-types/src/artist.rs` - 类型定义
- 更新 `crates/ytmusicapi-types/src/lib.rs`
- 更新 `crates/ytmusicapi-types/src/endpoint.rs`

### 批量生成所有endpoints
```bash
cargo run -p endpoint-generator -- generate-all
```

默认跳过已存在的endpoints，强制重新生成：
```bash
cargo run -p endpoint-generator -- generate-all --skip-existing=false
```

## 📝 添加新的Endpoint

1. **在 `tools/endpoint-generator/src/endpoint_config.rs` 中添加配置**

```rust
EndpointConfig::new(
    "get_new_endpoint",                  // Python函数名
    Some("example_id_or_param"),        // 示例参数
    RequestType::SingleString            // 请求类型
)
```

2. **在 `tests/features/endpoints.feature` 中添加测试场景**

```gherkin
场景: 测试新endpoint
  当 我调用endpoint "get_new_endpoint" with参数 "example_param"
  那么 响应应该是有效的JSON
```

3. **生成代码**

```bash
cargo run -p endpoint-generator -- generate get_new_endpoint -a "example_param"
```

## 🧪 运行测试

### 运行所有BDD测试
```bash
cargo test --test cucumber
```

### 运行特定场景
```bash
cargo test --test cucumber -- --name "获取艺术家信息"
```

### 使用标签过滤
```bash
cargo test --test cucumber -- --tags @artist
```

## 📊 进度跟踪

查看当前进度：
```bash
cargo run -p endpoint-generator -- list
```

生成进度报告：
```bash
cargo run -p endpoint-generator -- list > progress.txt
```

## 🐛 常见问题

### Q: YTMUSICAPI_COOKIE未设置
**A**: 创建 `.env` 文件并设置cookie：
```bash
YTMUSICAPI_COOKIE=your_cookie_here
```

### Q: Python ytmusicapi未安装
**A**:
```bash
pip install ytmusicapi
```

### Q: Cookie无效或过期
**A**: 从浏览器重新获取cookie：
1. 打开 https://music.youtube.com
2. 打开开发者工具 (F12)
3. 转到 Network 标签
4. 刷新页面
5. 找到任何请求，复制 Cookie 头

### Q: 生成的类型不正确
**A**:
1. 检查示例参数是否正确
2. 手动调整 `endpoint_config.rs` 中的RequestType
3. 重新生成：`cargo run -p endpoint-generator -- generate <endpoint> -a "<args>"`

## 🎓 RequestType说明

### Unit - 无参数
```rust
EndpointConfig::new("get_account_info", None, RequestType::Unit)
```

生成的Request:
```rust
pub struct AccountInfoRequest;
```

### SingleString - 单字符串参数
```rust
EndpointConfig::new("get_artist", Some("UCxxx"), RequestType::SingleString)
```

生成的Request:
```rust
pub struct ArtistRequest {
    pub id: String,
}
```

### JsonObject - JSON对象参数
```rust
EndpointConfig::new("search", Some(r#"{"query":"test"}"#), RequestType::JsonObject)
```

生成的Request:
```rust
pub struct SearchRequest {
    pub query: String,
    pub filter: Option<String>,
}
```

## 🚀 下一步

1. **完成所有基础endpoints**
   ```bash
   cargo run -p endpoint-generator -- generate-all
   ```

2. **运行完整测试套件**
   ```bash
   cargo test --test cucumber
   ```

3. **集成到CLI工具**
   - 更新 `crates/cmd/src/commands/call.rs`
   - 添加新的子命令

4. **添加文档**
   - 为每个endpoint添加示例
   - 更新API文档

## 📚 相关文档

- [endpoint-generator README](../tools/endpoint-generator/README.md)
- [Cucumber测试指南](https://cucumber.io/docs/cucumber/)
- [ytmusicapi Python文档](https://ytmusicapi.readthedocs.io/)

## 💡 最佳实践

1. **先写测试，再生成代码** - BDD的核心思想
2. **使用有效的示例参数** - 确保生成的类型完整
3. **定期运行测试** - 确保所有endpoints正常工作
4. **及时更新文档** - 记录特殊情况和注意事项
5. **版本控制** - 提交前运行完整测试套件

---

✨ 使用BDD方法，让AI辅助自动化开发，快速完成所有48个endpoints！
