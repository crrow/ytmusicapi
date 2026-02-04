# Endpoint Trait 使用指南

## 概述

`Endpoint` trait 提供了一个类型安全的方式来定义和使用 ytmusicapi 的 API 端点。每个自动生成的 Request 类型都实现了这个 trait。

## 自动生成的实现

对于每个 API（例如 `get_account_info`），构建脚本会自动生成：

```rust
// src/account_info.rs

/// Request type for this endpoint
pub struct AccountInfoRequest(String);

/// Endpoint configuration
pub struct AccountInfoEndpoint;

impl Endpoint for AccountInfoEndpoint {
    type Request = AccountInfoRequest;
    type Response = AccountInfoResponse;
    const FUNCTION_NAME: &'static str = "get_account_info";
}

/// Response type
pub struct AccountInfoResponse {
    // ...fields
}
```

## 在 Driver 层使用

在 `ytmusicapi-py` 或其他 driver 层，可以实现一个通用的 `call` 方法：

```rust
use ytmusicapi_types::endpoint::Endpoint;
use serde::Serialize;

pub struct YtMusicClient {
    // ... 你的客户端字段
}

impl YtMusicClient {
    /// 通用的 endpoint 调用方法
    pub async fn call<E: Endpoint>(&self, request: &E::Request) -> Result<E::Response>
    where
        E::Request: Serialize,
    {
        let function_name = E::FUNCTION_NAME;
        let request_json = serde_json::to_string(request)?;

        // 调用 Python FFI 或 HTTP 客户端
        // ...

        // 返回解析后的响应
        Ok(response)
    }
}
```

## 使用示例

### 基本用法

```rust
use ytmusicapi_types::{
    account_info::{AccountInfoEndpoint, AccountInfoRequest},
    playlist::{PlaylistEndpoint, PlaylistRequest},
};

// 创建请求 - 使用 From/Into trait（由 derive_more 自动派生）
let account_info_req: AccountInfoRequest = "{}".into();
let playlist_req = PlaylistRequest::from(r#"{"playlistId": "RDCLAK5uy_..."}"#);

// 使用客户端调用 - 通过 Endpoint 类型指定 API
let client = YtMusicClient::new();
let account_info = client.call::<AccountInfoEndpoint>(&account_info_req).await?;
let playlist = client.call::<PlaylistEndpoint>(&playlist_req).await?;

// 类型安全：编译器知道返回类型
println!("Account: {:?}", account_info);
println!("Playlist: {:?}", playlist);
```

### 泛型函数

```rust
async fn call_with_retry<E: Endpoint>(
    client: &YtMusicClient,
    request: &E::Request,
    max_retries: u32,
) -> Result<E::Response>
where
    E::Request: Serialize,
{
    for attempt in 0..max_retries {
        match client.call::<E>(request).await {
            Ok(response) => return Ok(response),
            Err(e) if attempt < max_retries - 1 => {
                eprintln!("Attempt {} failed: {}, retrying...", attempt + 1, e);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

// 使用 - 通过 From/Into 创建请求
let request: AccountInfoRequest = "{}".into();
let response = call_with_retry::<AccountInfoEndpoint>(&client, &request, 3).await?;
```

### 批量调用

```rust
async fn batch_call<E: Endpoint>(
    client: &YtMusicClient,
    requests: Vec<E::Request>,
) -> Vec<Result<E::Response>>
where
    E::Request: Serialize + Send + 'static,
    E::Response: Send + 'static,
{
    let mut tasks = vec![];

    for request in requests {
        let client = client.clone();
        tasks.push(tokio::spawn(async move {
            client.call::<E>(&request).await
        }));
    }

    let mut results = vec![];
    for task in tasks {
        results.push(task.await.unwrap());
    }

    results
}

// 使用
let requests = vec![
    AccountInfoRequest::from("{}"),
    AccountInfoRequest::from("{}"),
];
let results = batch_call::<AccountInfoEndpoint>(&client, requests).await;
```

## 优势

1. **类型安全**：编译时验证请求和响应类型匹配
2. **代码复用**：所有 endpoint 共享相同的调用逻辑
3. **易于扩展**：添加新 API 时只需添加 JSON 文件，自动生成代码
4. **统一接口**：所有 API 调用方式一致
5. **可组合**：容易编写泛型函数处理任意 endpoint

## 认证控制

可以通过 `needs_auth()` 方法控制是否需要认证：

```rust
impl YtMusicClient {
    pub async fn call<E: Endpoint>(&self, endpoint: &E) -> Result<E::Response> {
        let mut request_builder = /* ... */;

        if endpoint.needs_auth() {
            // 添加认证 headers
            request_builder = request_builder.header("Authorization", &self.auth_token);
        }

        // 发送请求
        // ...
    }
}
```

## 自定义实现

如果需要自定义某个 endpoint 的行为，可以手动维护 request.rs 文件。
构建脚本会检测手动维护的文件（没有 "Auto-generated" 标记），不会覆盖它们。

```rust
// 手动维护的 request.rs（移除或不包含 "Auto-generated" 标记）
pub struct CustomRequest {
    pub some_field: String,
}

impl Endpoint for CustomRequest {
    type Request = Self;
    type Response = CustomResponse;

    const FUNCTION_NAME: &'static str = "custom_method";

    fn request(&self) -> &Self::Request {
        self
    }

    // 自定义认证需求
    fn needs_auth(&self) -> bool {
        false  // 这个 endpoint 不需要认证
    }
}
```
