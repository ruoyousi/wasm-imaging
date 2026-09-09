# 快图 - 前端应用

基于 Vue 3 + Tailwind CSS 构建的图像处理前端应用，集成 WebAssembly 模块实现高性能图像处理。

## 技术栈

- **框架**: Vue 3 + TypeScript
- **样式**: Tailwind CSS
- **裁剪组件**: vue-advanced-cropper
- **构建工具**: Vite

## 项目结构

```
frontend/
├── public/
│   └── favicon.svg          # 应用图标
├── src/
│   ├── assets/
│   │   └── main.css         # 全局样式 + Tailwind 配置
│   ├── components/
│   │   └── ImageProcessor.vue  # 图像处理主组件
│   ├── lib/
│   │   └── utils.ts         # 工具函数
│   ├── wasm/                # wasm-pack 输出目录
│   ├── App.vue              # 根组件
│   └── main.ts              # 入口文件
├── index.html
├── package.json
├── tsconfig.json
└── vite.config.ts
```

## 快速开始

### 安装依赖

```bash
pnpm install
```

### 启动开发服务器

```bash
pnpm dev
```

### 构建生产版本

```bash
pnpm build
```

### 类型检查

```bash
pnpm type-check
```

## 功能说明

### 图像处理功能

- **灰度转换** - 将彩色图片转换为灰度图
- **图像裁剪** - 支持自由裁剪，可拖动控制点调整区域
- **图像旋转** - 向左/向右 90° 旋转
- **图像翻转** - 水平/垂直翻转
- **图片重置** - 恢复到原始图片
- **图片下载** - 导出处理后的图片

### WASM 集成

前端通过 `src/wasm/` 目录下的 WASM 模块调用 Rust 编写的图像处理算法，实现高性能的本地图片处理。

## 相关链接

- [Vite 配置参考](https://vite.dev/config/)
- [Vue 3 文档](https://vuejs.org/)
- [Tailwind CSS 文档](https://tailwindcss.com/)
