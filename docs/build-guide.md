# 口袋龙虾 构建指南

## 环境要求

- Node.js >= 18
- Yarn
- Rust + Cargo（Tauri 构建需要）
- 系统依赖（Linux）：libwebkit2gtk-4.0-dev, libssl-dev, libgtk-3-dev

## 安装 Rust（如果没有）

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

## 安装依赖

```bash
cd pocket-lobster
yarn install
```

## 开发模式

```bash
# Web 版开发
yarn dev

# 桌面版开发
yarn app:dev
```

## 构建桌面版

```bash
# 构建当前平台
yarn app:build

# 产出位置：
# Windows: src-tauri/target/release/口袋龙虾.exe
# macOS:   src-tauri/target/release/bundle/dmg/口袋龙虾.dmg
# Linux:   src-tauri/target/release/bundle/appimage/口袋龙虾.AppImage
```

## 制作 U 盘

1. 格式化 U 盘为 exFAT（兼容 Windows/Mac/Linux）
2. 复制到 U 盘根目录：
   ```
   /口袋龙虾.exe          ← Windows
   /口袋龙虾.app/         ← Mac（如果做 Mac 版）
   /口袋龙虾.AppImage     ← Linux（如果做 Linux 版）
   /data/                  ← 空目录，运行后自动写入数据
   /README.txt             ← 使用说明
   ```
3. 首次运行后，data/ 目录会自动生成：
   - memory.json（记忆）
   - profile.json（用户画像）
   - conversations/（对话历史）

## 交叉编译（在 Mac 上构建 Windows 版）

Tauri 不直接支持交叉编译。推荐方案：
- 用 GitHub Actions 自动构建三平台
- 或在 Windows 虚拟机/实体机上构建

### GitHub Actions 配置

见 `.github/workflows/build.yml`
