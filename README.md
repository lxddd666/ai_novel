# NovelAI - 智能小说创作平台

## 项目概述

**项目名称**: NovelAI - 智能小说创作平台
**项目类型**: 全栈Web应用 (AI辅助内容创作)
**核心功能**: 支持多AI模型的小说创作、角色管理、物品道具系统、情节大纲管理
**目标用户**: 网络小说作者、编剧、内容创作者

---

## 项目架构

### 技术栈

#### 后端 (Rust)
| 组件 | 技术 | 版本 |
|------|------|------|
| Web框架 | Axum | 0.7+ |
| ORM | SeaORM | 0.12+ |
| 数据库 | MySQL | 8.0+ |
| 认证 | JWT | 9.x |
| 密码加密 | bcrypt | 0.15 |

#### 前端 (React)
| 组件 | 技术 | 版本 |
|------|------|------|
| 框架 | React | 18.x |
| 构建工具 | Vite | 5.x |
| 路由 | React Router | 6.x |
| 状态管理 | Zustand | 4.x |
| HTTP客户端 | Axios | 1.x |

### 项目结构

```
/backend
├── src/
│   ├── main.rs              # 入口
│   ├── lib.rs               # 库入口
│   ├── config.rs            # 配置管理
│   ├── db.rs                # 数据库连接
│   ├── error.rs             # 错误处理
│   ├── response.rs           # 响应格式
│   ├── auth/                # 认证模块
│   │   ├── mod.rs
│   │   ├── jwt.rs           # JWT工具
│   │   └── middleware.rs    # 认证中间件
│   ├── models/              # 数据模型
│   │   ├── user.rs          # 用户模型
│   │   ├── ai_config.rs     # AI配置模型
│   │   ├── novel.rs         # 小说模型
│   │   ├── chapter.rs       # 章节模型
│   │   ├── character.rs     # 角色模型
│   │   ├── item.rs          # 物品模型
│   │   ├── outline.rs       # 大纲模型
│   │   └── plot_hole.rs     # 坑模型
│   ├── handlers/            # API处理器
│   │   ├── mod.rs           # 所有路由和处理器
│   │   └── test.rs          # 测试路由
│   └── services/            # 业务逻辑(预留)
├── migrations/              # 数据库迁移
├── Cargo.toml
├── .env
└── .env.example

/frontend
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── api/                 # API层
│   ├── components/          # 通用组件
│   ├── pages/               # 页面组件
│   ├── stores/              # Zustand状态管理
│   ├── hooks/               # 自定义Hooks
│   ├── styles/              # 样式文件
│   ├── types/               # TypeScript类型
│   └── utils/               # 工具函数
├── public/
├── index.html
├── package.json
├── vite.config.ts
└── .env
```

### 数据库设计

#### 核心表结构

1. **user** - 用户表
2. **ai_config** - AI配置表
3. **novel** - 小说表
4. **chapter** - 章节表
5. **character** - 角色表
6. **item** - 物品表
7. **outline** - 大纲表
8. **plot_hole** - 坑表

---

## 启动方法

### 前置要求

1. **MySQL 8.0+** 运行在 localhost:3306
2. **Rust 1.70+** (后端)
3. **Node.js 18+** (前端)

### 后端启动

```bash
# 1. 进入后端目录
cd /Users/macos/Documents/rust/src/ai_node/backend

# 2. 确保数据库存在
mysql -h 127.0.0.1 -u root -p123456 -e "CREATE DATABASE IF NOT EXISTS novel_ai;"

# 3. 运行后端 (端口 3000)
cargo run
```

### 前端启动

```bash
# 1. 进入前端目录
cd /Users/macos/Documents/rust/src/ai_node/frontend

# 2. 安装依赖 (首次)
pnpm install

# 3. 运行开发服务器 (端口 5173)
pnpm run dev
```

### 访问地址

- 前端: http://localhost:5173
- 后端API: http://localhost:3000

---

## API 接口文档

### 基础信息

- **Base URL**: `http://localhost:3000`
- **Content-Type**: `application/json`
- **注意**: 当前版本使用硬编码 user_id=1 进行开发测试

---

### 1. 认证模块

#### 注册用户
```
POST /api/auth/register
Body: {
  "username": "string",
  "email": "string",
  "password": "string"
}
Response: "registered"
```

#### 登录
```
POST /api/auth/login
Body: {
  "username": "string",
  "password": "string"
}
Response: "token"
```

#### 获取当前用户
```
GET /api/auth/me
Response: "user info"
```

---

### 2. AI配置模块

#### 获取AI配置列表
```
GET /api/ai-configs
Response: {
  "data": [
    {
      "id": 1,
      "user_id": 1,
      "name": "OpenAI",
      "provider": "openai",
      "base_url": "https://api.openai.com",
      "is_enabled": true,
      "created_at": "2026-03-10T16:35:27"
    }
  ]
}
```

#### 创建AI配置
```
POST /api/ai-configs
Body: {
  "name": "OpenAI",
  "provider": "openai",
  "api_key": "sk-xxx",
  "base_url": "https://api.openai.com",
  "is_enabled": true
}
Response: { ...AI配置对象... }
```

#### 获取单个AI配置
```
GET /api/ai-configs/:id
Response: { ...AI配置对象... }
```

#### 更新AI配置
```
PUT /api/ai-configs/:id
Body: {
  "name": "OpenAI",
  "provider": "openai",
  "api_key": "sk-xxx",
  "base_url": "https://api.openai.com",
  "is_enabled": true
}
Response: { ...AI配置对象... }
```

#### 删除AI配置
```
DELETE /api/ai-configs/:id
Response: "deleted"
```

---

### 3. 小说模块

#### 获取小说列表
```
GET /api/novels
Response: {
  "data": [
    {
      "id": 1,
      "user_id": 1,
      "title": "My First Novel",
      "description": "A test novel",
      "settings": null,
      "created_at": "2026-03-10T16:35:33",
      "updated_at": "2026-03-10T16:35:32"
    }
  ]
}
```

#### 创建小说
```
POST /api/novels
Body: {
  "title": "string",
  "description": "string (optional)"
}
Response: { ...小说对象... }
```

#### 获取小说详情
```
GET /api/novels/:id
Response: { ...小说对象... }
```

#### 更新小说
```
PUT /api/novels/:id
Body: {
  "title": "string",
  "description": "string"
}
Response: { ...小说对象... }
```

#### 删除小说
```
DELETE /api/novels/:id
Response: "deleted"
```

---

### 4. 章节模块

#### 获取章节列表
```
GET /api/novels/:novel_id/chapters
Response: {
  "data": [
    {
      "id": 1,
      "novel_id": 1,
      "chapter_number": 1,
      "title": "第一章",
      "content": "...",
      "outline_id": null,
      "status": 0,
      "word_count": 0,
      "created_at": "...",
      "updated_at": "..."
    }
  ]
}
```

#### 创建章节
```
POST /api/novels/:novel_id/chapters
Body: {
  "chapter_number": 1,
  "title": "string",
  "content": "string (optional)"
}
Response: { ...章节对象... }
```

#### 获取章节详情
```
GET /api/chapters/:id
Response: { ...章节对象... }
```

#### 更新章节
```
PUT /api/chapters/:id
Body: {
  "title": "string",
  "content": "string",
  "status": 0
}
Response: { ...章节对象... }
```

#### 删除章节
```
DELETE /api/chapters/:id
Response: "deleted"
```

---

### 5. 角色模块

#### 获取角色列表
```
GET /api/novels/:novel_id/characters
Response: {
  "data": [
    {
      "id": 1,
      "novel_id": 1,
      "name": "Hero",
      "avatar_url": null,
      "personality": "Brave",
      "background": "Born in a small village",
      "relation_to_main": null,
      "current_location": null,
      "is_dead": false,
      "has_future_plot": false,
      "character_arc": null,
      "created_at": "...",
      "updated_at": "..."
    }
  ]
}
```

#### 创建角色
```
POST /api/novels/:novel_id/characters
Body: {
  "name": "string",
  "personality": "string (optional)",
  "background": "string (optional)",
  "relation_to_main": "string (optional)"
}
Response: { ...角色对象... }
```

#### 获取角色详情
```
GET /api/characters/:id
Response: { ...角色对象... }
```

#### 更新角色
```
PUT /api/characters/:id
Body: {
  "name": "string",
  "personality": "string",
  "background": "string",
  "current_location": "string",
  "is_dead": false,
  "has_future_plot": false
}
Response: { ...角色对象... }
```

#### 删除角色
```
DELETE /api/characters/:id
Response: "deleted"
```

---

### 6. 物品模块

#### 获取物品列表
```
GET /api/novels/:novel_id/items
Response: {
  "data": [
    {
      "id": 1,
      "novel_id": 1,
      "name": "魔法剑",
      "description": "一把神奇的剑",
      "image_url": null,
      "category": "武器",
      "function_desc": "可以斩断一切",
      "current_holder": null,
      "current_location": null,
      "created_at": "...",
      "updated_at": "..."
    }
  ]
}
```

#### 创建物品
```
POST /api/novels/:novel_id/items
Body: {
  "name": "string",
  "description": "string (optional)",
  "category": "string (optional)",
  "function_desc": "string (optional)"
}
Response: { ...物品对象... }
```

#### 获取物品详情
```
GET /api/items/:id
Response: { ...物品对象... }
```

---

### 7. 大纲模块

#### 获取大纲列表
```
GET /api/novels/:novel_id/outlines
Response: {
  "data": [
    {
      "id": 1,
      "novel_id": 1,
      "chapter_id": null,
      "title": "副本1",
      "map_name": "森林",
      "summary": "...",
      "plot_points": null,
      "turning_point": null,
      "characters_involved": null,
      "items_involved": null,
      "character_growth": null,
      "status": 0,
      "created_at": "...",
      "updated_at": "..."
    }
  ]
}
```

#### 创建大纲
```
POST /api/novels/:novel_id/outlines
Body: {
  "title": "string (optional)",
  "map_name": "string (optional)",
  "summary": "string (optional)"
}
Response: { ...大纲对象... }
```

#### 获取大纲详情
```
GET /api/outlines/:id
Response: { ...大纲对象... }
```

#### 更新大纲
```
PUT /api/outlines/:id
Body: {
  "title": "string",
  "map_name": "string",
  "summary": "string",
  "status": 0
}
Response: { ...大纲对象... }
```

---

### 8. 坑模块

#### 获取坑列表
```
GET /api/outlines/:outline_id/plot-holes
Response: {
  "data": [
    {
      "id": 1,
      "outline_id": 1,
      "title": "为什么主角会死",
      "description": "需要填坑",
      "status": 0,
      "filled_at": null,
      "related_outline_id": null,
      "created_at": "..."
    }
  ]
}
```

#### 创建坑
```
POST /api/outlines/:outline_id/plot-holes
Body: {
  "title": "string",
  "description": "string (optional)"
}
Response: { ...坑对象... }
```

#### 获取坑详情
```
GET /api/plot-holes/:id
Response: { ...坑对象... }
```

#### 更新坑状态
```
PUT /api/plot-holes/:id
Body: {
  "status": 1  // 0=未填, 1=已填
}
Response: { ...坑对象... }
```

---

## 状态说明

### 章节状态 (status)
- `0` - 未开始
- `1` - 大纲生成中
- `2` - 内容生成中
- `3` - 已完成

### 坑状态 (status)
- `0` - 未填
- `1` - 已填

### 角色状态
- `is_dead` - 是否下线
- `has_future_plot` - 是否有后续剧情

---

## 注意事项

1. **开发模式**: 当前版本所有API使用硬编码的 `user_id=1`，生产环境需要实现完整的JWT认证
2. **数据库**: 需要预先创建 `novel_ai` 数据库
3. **CORS**: 后端已配置允许所有源的跨域请求
4. **API Key**: AI配置的api_key字段在序列化时会被跳过，不会返回给前端
