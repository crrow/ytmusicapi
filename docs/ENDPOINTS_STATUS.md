# YouTube Music API Endpoints实现状态

## 📊 总览

- ✅ **已实现**: 18个endpoints
- ❌ **待实现**: 17个endpoints（需要特殊认证或额外参数）
- 📈 **完成度**: 51.4%

最后更新: 2026-02-05

## ✅ 已实现的Endpoints

### Browsing (浏览)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| Artist | `get_artist` | ✅ | 获取艺术家信息 |
| Album | `get_album` | ✅ | 获取专辑信息 |
| AlbumBrowseId | `get_album_browse_id` | ✅ | 获取专辑浏览ID |
| User | `get_user` | ✅ | 获取用户信息 |
| Song | `get_song` | ✅ | 获取歌曲信息 |
| Lyrics | `get_lyrics` | ✅ | 获取歌词 |

### Search (搜索)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| Search | `search` | ✅ | 搜索内容 |
| SearchSongs | `search_songs` | ✅ | 搜索歌曲 |
| SearchSuggestions | `get_search_suggestions` | ✅ | 获取搜索建议 |

### Explore & Home (探索和首页)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| Home | `get_home` | ✅ | 获取首页内容 |
| Explore | `get_explore` | ✅ | 获取探索页面 |
| MoodCategories | `get_mood_categories` | ✅ | 获取心情分类 |
| Charts | `get_charts` | ✅ | 获取排行榜 |

### Watch (播放)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| WatchPlaylist | `get_watch_playlist` | ✅ | 获取播放列表 |

### Library (音乐库)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| LibraryPlaylists | `get_library_playlists` | ✅ | 获取用户播放列表 |
| LibrarySongs | `get_library_songs` | ✅ | 获取音乐库歌曲 |
| LibraryAlbums | `get_library_albums` | ✅ | 获取音乐库专辑 |
| LibraryArtists | `get_library_artists` | ✅ | 获取音乐库艺术家 |
| LibraryPodcasts | `get_library_podcasts` | ✅ | 获取音乐库播客 |
| LibraryChannels | `get_library_channels` | ✅ | 获取音乐库频道 |

### Uploads (上传)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| LibraryUploadSongs | `get_library_upload_songs` | ✅ | 获取上传的歌曲 |
| LibraryUploadArtists | `get_library_upload_artists` | ✅ | 获取上传的艺术家 |
| LibraryUploadAlbums | `get_library_upload_albums` | ✅ | 获取上传的专辑 |

### Playlists (播放列表)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| Playlist | `get_playlist` | ✅ | 获取播放列表 |
| PlaylistAudio | `get_playlist_audio` | ✅ | 获取音频播放列表 |
| PlaylistCollaborative | `get_playlist_collaborative` | ✅ | 获取协作播放列表 |
| PlaylistPublic | `get_playlist_public` | ✅ | 获取公开播放列表 |

### Account (账户)

| Endpoint | Function Name | 状态 | 备注 |
|----------|--------------|------|------|
| AccountInfo | `get_account_info` | ✅ | 获取账户信息 |

## ❌ 待实现的Endpoints

以下endpoints由于特殊限制暂未实现：

### 需要额外参数

| Endpoint | Function Name | 失败原因 | 解决方案 |
|----------|--------------|----------|----------|
| ArtistAlbums | `get_artist_albums` | 缺少required `params`参数 | 需要研究正确的params格式 |
| UserPlaylists | `get_user_playlists` | 缺少required `params`参数 | 需要研究正确的params格式 |
| UserVideos | `get_user_videos` | 缺少required `params`参数 | 需要研究正确的params格式 |
| ChannelEpisodes | `get_channel_episodes` | 缺少required `params`参数 | 需要研究正确的params格式 |

### 需要用户登录

| Endpoint | Function Name | 失败原因 | 解决方案 |
|----------|--------------|----------|----------|
| LikedSongs | `get_liked_songs` | 需要登录状态 | 需要有效的已登录用户cookie |
| SavedEpisodes | `get_saved_episodes` | 需要登录状态 | 需要有效的已登录用户cookie |
| History | `get_history` | 需要登录状态 | 需要有效的已登录用户cookie |
| LibraryUploadArtist | `get_library_upload_artist` | 需要登录状态 | 需要有效的已登录用户cookie |
| LibraryUploadAlbum | `get_library_upload_album` | 需要登录状态 | 需要有效的已登录用户cookie |

### API错误或不存在

| Endpoint | Function Name | 失败原因 | 解决方案 |
|----------|--------------|----------|----------|
| SongRelated | `get_song_related` | HTTP 400: Bad Request | 检查示例参数是否正确 |
| MoodPlaylists | `get_mood_playlists` | HTTP 404: Not Found | 检查示例参数是否有效 |
| Channel | `get_channel` | 响应格式不匹配 | 可能需要不同的解析逻辑 |
| Podcast | `get_podcast` | 响应格式不匹配 | 可能需要不同的解析逻辑 |
| Episode | `get_episode` | HTTP 404: Not Found | 检查示例参数是否有效 |
| EpisodesPlaylist | `get_episodes_playlist` | 响应格式不匹配 | 可能需要不同的解析逻辑 |

### Python库中不存在

| Endpoint | Function Name | 失败原因 | 解决方案 |
|----------|--------------|----------|----------|
| LibraryArtistSubscriptions | `get_library_artist_subscriptions` | Python方法不存在 | 确认ytmusicapi库版本 |
| TasteProfile | `get_taste_profile` | Python方法不存在 | 可能是新API或已废弃 |

## 🛠️ 使用方法

### 列出所有endpoints

```bash
cargo run -p endpoint-generator -- list
```

### 调用已实现的endpoint

```bash
# 通过CLI
cargo run -p ytmusicapi-cmd -- call get_artist "UCmMUZbaYdNH0bEd1PAlAqsA"

# 通过Rust代码
use ytmusicapi_py::YTMusic;
use ytmusicapi_types::artist::ArtistEndpoint;

let client = YTMusic::new(cookie)?;
let artist = client.call::<ArtistEndpoint>("UCmMUZbaYdNH0bEd1PAlAqsA".into())?;
```

## 📝 开发说明

### 添加新endpoint

1. 在`endpoint_config.rs`中添加配置
2. 运行生成工具：
   ```bash
   cargo run -p endpoint-generator -- generate <endpoint_name> -a "<example_args>"
   ```
3. 工具会自动：
   - 调用Python获取响应
   - 保存JSON到test/data/
   - 触发build.rs生成Rust类型
   - 更新endpoint.rs

### 修复失败的endpoints

对于失败的endpoints，需要：

1. **参数问题**: 研究Python API文档，找到正确的参数格式
2. **登录问题**: 使用已登录用户的cookie
3. **API错误**: 验证示例参数是否有效
4. **方法不存在**: 检查ytmusicapi库版本或API变更

## 🎯 下一步计划

1. ✅ **Phase 1**: 实现基础endpoints (18/35, 51%) - **已完成**
2. 🔄 **Phase 2**: 修复需要额外参数的endpoints (4个)
3. 🔄 **Phase 3**: 实现需要登录的endpoints (5个)
4. 🔄 **Phase 4**: 修复API错误的endpoints (6个)
5. ⏳ **Phase 5**: 研究Python库中不存在的endpoints (2个)

## 📚 相关文档

- [BDD工作流程](./BDD_WORKFLOW.md)
- [endpoint-generator工具](../tools/endpoint-generator/README.md)
- [ytmusicapi Python文档](https://ytmusicapi.readthedocs.io/)
