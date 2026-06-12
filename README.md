# KnowFlow 知识库使用手册

## 1. 项目简介

KnowFlow 是一个基于 Rust 和 Vue3 构建的知识库管理系统，提供文档管理、评论互动、全文搜索等功能。

## 2. 技术栈

### 后端 (Rust)
- **Web框架**: Axum
- **数据库**: PostgreSQL (SQLx)
- **缓存**: Redis
- **认证**: JWT + Argon2
- **对象存储**: MinIO (可选)

### 前端 (Vue3)
- **框架**: Vue 3 + TypeScript
- **构建工具**: Vite
- **状态管理**: Pinia
- **路由**: Vue Router
- **UI**: 自定义组件

## 3. 环境要求

### 必需服务
- Rust 1.75+
- Node.js 18+
- PostgreSQL 14+
- Redis 7+

### 可选服务
- MinIO (文件存储)
- Elasticsearch (全文搜索)

## 4. 快速开始

### 4.1 克隆项目
```bash
git clone <repository-url>
cd KnowFlow
```

### 4.2 配置环境变量
```bash
cd backend
cp .env.example .env
# 编辑 .env 文件，配置数据库和Redis连接
```

### 4.3 启动数据库
```bash
# 使用 Docker Compose 启动 PostgreSQL 和 Redis
docker-compose up -d
```

### 4.4 初始化数据库
```bash
cd backend
psql -U postgres -d knowflow -f migrations/001_initial.sql
```

### 4.5 启动后端
```bash
cd backend
cargo run --package knowflow-server
```

### 4.6 启动前端
```bash
cd frontend
npm install
npm run dev
```

### 4.7 访问应用
- 前端: http://localhost:5173
- 后端API: http://localhost:8080

## 5. 功能说明

### 5.1 用户认证
- **注册**: 访问 /register 页面，填写用户名、邮箱、密码
- **登录**: 访问 /login 页面，输入用户名和密码
- **退出**: 点击右上角用户名，选择"退出登录"

### 5.2 文档管理
- **浏览文档**: 访问 /documents 页面
- **创建文档**: 登录后点击"新建文档"按钮
- **编辑文档**: 在文档详情页点击"编辑"按钮（仅作者可编辑）
- **删除文档**: 在文档详情页点击"删除"按钮（仅作者可删除）

### 5.3 评论功能
- **发表评论**: 在文档详情页底部输入评论内容
- **点赞评论**: 点击评论下方的"👍"按钮
- **删除评论**: 仅可删除自己发表的评论

### 5.4 搜索功能
- **搜索文档**: 访问 /search 页面，输入关键词搜索

## 6. API 接口

### 6.1 认证接口
- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录

### 6.2 用户接口
- `GET /api/users/me` - 获取当前用户信息

### 6.3 文档接口
- `GET /api/documents` - 获取文档列表
- `GET /api/documents/:id` - 获取文档详情
- `POST /api/documents` - 创建文档
- `PUT /api/documents/:id` - 更新文档
- `DELETE /api/documents/:id` - 删除文档

### 6.4 评论接口
- `GET /api/comments?document_id=:id` - 获取评论列表
- `POST /api/comments` - 创建评论
- `DELETE /api/comments/:id` - 删除评论
- `POST /api/comments/:id/like` - 点赞评论

### 6.5 搜索接口
- `GET /api/search?keyword=:keyword` - 搜索文档

## 7. 项目结构

```
KnowFlow/
├── backend/                    # Rust 后端
│   ├── core/                   # 基础层（配置、模型、错误处理）
│   ├── repository/             # 数据访问层
│   ├── service/                # 业务逻辑层
│   ├── api/                    # 接口层（路由、处理器）
│   └── server/                 # 应用入口
├── frontend/                   # Vue3 前端
│   ├── src/
│   │   ├── api/                # API 调用
│   │   ├── components/         # 组件
│   │   ├── views/              # 页面视图
│   │   ├── stores/             # 状态管理
│   │   └── router/             # 路由配置
│   └── ...
├── docker-compose.yml          # Docker 配置
└── README.md
```

## 8. 开发指南

### 8.1 后端开发
```bash
cd backend
# 运行测试
cargo test

# 检查代码
cargo clippy

# 格式化代码
cargo fmt
```

### 8.2 前端开发
```bash
cd frontend
# 开发模式
npm run dev

# 构建生产版本
npm run build

# 类型检查
npm run type-check
```

## 9. 部署

### 9.1 Docker 部署
```bash
docker-compose up -d
```

### 9.2 手动部署
1. 构建后端: `cargo build --release`
2. 构建前端: `npm run build`
3. 配置 Nginx 反向代理
4. 启动服务

## 10. 常见问题

### Q: 数据库连接失败？
A: 检查 .env 文件中的 DATABASE_URL 配置，确保 PostgreSQL 服务已启动。

### Q: Redis 连接失败？
A: 检查 .env 文件中的 REDIS_URL 配置，确保 Redis 服务已启动。

### Q: 前端无法访问后端 API？
A: 检查 vite.config.ts 中的代理配置，确保后端服务已启动。

### Q: 无法删除/编辑文档？
A: 只有文档作者可以编辑或删除自己的文档，管理员可以管理所有文档。

## 11. 贡献指南

1. Fork 项目
2. 创建功能分支
3. 提交更改
4. 推送到分支
5. 创建 Pull Request

## 12. 许可证

MIT License