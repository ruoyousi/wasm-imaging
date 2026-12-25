# 快图 - 免费在线图片处理工具

基于 WebAssembly 的高性能图像处理应用，使用 Rust 编写核心算法，Vue 3 构建用户界面。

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
