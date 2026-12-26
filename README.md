# 快图 - 免费在线图片处理工具

基于 WebAssembly 的高性能图像处理应用，使用 Rust 编写核心算法，Vue 3 构建用户界面。

在线体验：<https://wasm-imaging.cd-ii.com>

## 功能特性

- **灰度转换** - 将彩色图片转换为灰度图
- **图像裁剪** - 支持自由裁剪，可拖动控制点调整裁剪区域
- **图像旋转** - 支持向左/向右 90° 旋转
- **图像翻转** - 支持水平/垂直翻转
- **图片重置** - 恢复到原始图片状态
- **图片下载** - 导出处理后的图片

## 技术栈

- **前端**: Vue 3 + TypeScript + Tailwind CSS
- **WASM 模块**: Rust + wasm-pack
- **裁剪组件**: vue-advanced-cropper
- **构建工具**: Vite

## 项目结构

```
wasm-imaging/
├── wasm-module/              # Rust WASM 模块
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs           # 图像处理核心算法
└── frontend/                 # Vue 3 前端应用
    ├── package.json
    ├── vite.config.ts
    └── src/
        ├── App.vue
        ├── main.ts
        ├── assets/
        │   └── main.css
        ├── components/
        │   └── ImageProcessor.vue
        ├── lib/
        │   └── utils.ts
        └── wasm/             # wasm-pack 输出
```

## 快速开始

### 环境要求

- Rust 工具链 (rustup, cargo)
- Node.js >= 22.18.0
- pnpm 包管理器

### 安装依赖

```bash
# 安装 wasm-pack
cargo install wasm-pack

# 安装前端依赖
cd frontend
pnpm install
```

### 构建 WASM 模块

```bash
cd wasm-module
wasm-pack build --target web --out-dir ../frontend/src/wasm
```

### 启动开发服务器

```bash
cd frontend
pnpm dev
```

### 生产构建

```bash
cd frontend
pnpm build
```

## 在线部署（Cloudflare Workers）

线上地址：<https://wasm-imaging.cd-ii.com>（备用 <https://wasm-imaging.yxming99.workers.dev>）

站点以 Cloudflare Workers「静态资源」方式托管，自定义域由 Workers 自动创建 DNS 记录并签发证书。**不要用 Cloudflare Pages 的自定义域**：Pages 需要 Zone.DNS 编辑权限，普通 wrangler OAuth 令牌没有该权限；且同一域名若已挂在 Pages 项目上，Worker 侧不会再生成 DNS 记录。

### 部署配置

`frontend/wrangler.toml`：

```toml
name = "wasm-imaging"
compatibility_date = "2025-12-01"
workers_dev = true

routes = [
  { pattern = "wasm-imaging.cd-ii.com", custom_domain = true }
]

[assets]
directory = "./dist"
```

两个注意点：

- `routes` 必须写在 `[assets]` 之前，否则会被 TOML 归入 assets 字段并报 `Unexpected fields`；
- 纯静态资源 Worker 不要再写 `main` 入口，只声明 `[assets]`。

### 部署步骤

```bash
# 1. 构建产物：改了 Rust 代码时先重编 WASM，再构建前端
cd wasm-module
wasm-pack build --target web --out-dir ../frontend/src/wasm
cd ../frontend
pnpm install
pnpm build          # 产物输出到 frontend/dist

# 2. 认证（二选一）
npx wrangler login  # 浏览器 OAuth 授权
```

```powershell
# 或者用环境变量（PowerShell）
$env:CLOUDFLARE_API_TOKEN  = "<Cloudflare API token>"
$env:CLOUDFLARE_ACCOUNT_ID = "<account id>"
```

```bash
# 3. 部署（在 frontend 目录执行，每次发布只需这一步）
cd frontend
npx wrangler deploy
```

部署成功会输出两个地址：`https://wasm-imaging.yxming99.workers.dev` 与 `wasm-imaging.cd-ii.com (custom domain)`。

### 部署后核对

```powershell
Resolve-DnsName wasm-imaging.cd-ii.com -Server 1.1.1.1       # 返回 Cloudflare 代理 A 记录
curl.exe -I https://wasm-imaging.cd-ii.com/                   # 200 text/html
curl.exe -I https://wasm-imaging.cd-ii.com/assets/<hash>.wasm # 200 application/wasm
```

- `/index.html` 会 307 跳转到 `/`，属 Workers 静态资源的正常行为；
- 自定义域刚生效时首次访问可能返回 500，重试即 200（证书 / DNS 传播的瞬时状态）；
- wasm 必须由服务端以 `application/wasm` 返回，否则浏览器无法用 `instantiateStreaming` 加载；
- 线上构建产物文件名带内容 hash（如 `assets/index-DCR93Y5f.js`），每次 `pnpm build` 后文件名会变化，属正常。

## 使用说明

1. 点击「上传图片」按钮选择本地图片
2. 使用工具栏按钮进行图片处理：
   - 灰度转换：将图片转为黑白
   - 裁剪：点击后弹出裁剪窗口，拖动控制点调整区域
   - 旋转/翻转：对图片进行旋转或翻转操作
   - 重置：恢复到原始图片
   - 下载：保存处理后的图片

## License

本项目采用 [MIT](./LICENSE) 许可证。
