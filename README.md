# 🎯 彩票预测系统

基于Tauri 2.0 + Vue 3 + Rust的彩票预测应用，提供智能号码预测和数据分析功能。

## ✨ 功能特点

- 🔮 **智能预测**: 基于历史数据的号码预测
- 📊 **多算法支持**: 频率分析、冷热号分析、统计分析、机器学习
- 📈 **实时数据**: 从网络获取最新开奖数据
- 📱 **现代界面**: 美观的响应式设计
- ⚡ **高性能**: Rust后端确保快速计算

## 🚀 技术栈

- **前端**: Vue 3 + Element Plus
- **后端**: Rust + Tauri 2.0
- **构建**: Vite
- **样式**: 现代CSS3动画和渐变

## 📦 安装运行

### 前置要求
- Node.js 16+
- Rust 1.70+
- Tauri CLI

### 安装步骤

1. **克隆项目**
```bash
git clone [your-repo-url]
cd lottery-predictor
```

2. **安装依赖**
```bash
npm install
```

3. **运行开发服务器**
```bash
npm run tauri dev
```

4. **构建生产版本**
```bash
npm run tauri build
```

## 🎯 使用说明

### 基本功能

1. **数据获取**: 应用会自动获取历史开奖数据
2. **选择算法**: 从下拉菜单选择预测算法
3. **设置数据量**: 调整历史数据条数影响预测准确性
4. **开始预测**: 点击"开始预测"按钮生成号码

### 预测算法

- **频率分析**: 基于历史出现频率预测
- **冷热号分析**: 结合热门和冷门号码
- **统计分析**: 使用统计模型计算概率
- **机器学习**: 综合多种算法的集成学习

### 数据分析

- **热号排行**: 显示近期最常出现的号码
- **冷号排行**: 显示近期最少出现的号码
- **历史数据**: 完整的开奖记录查看

## 🔧 开发指南

### 项目结构

```
lottery-predictor/
├── src/                    # Vue前端代码
├── src-tauri/             # Rust后端代码
│   ├── src/
│   │   ├── lottery_api.rs # 数据获取模块
│   │   ├── prediction.rs  # 预测算法模块
│   │   ├── models.rs      # 数据模型
│   │   └── lib.rs         # Tauri命令处理
│   └── Cargo.toml         # Rust依赖
├── package.json           # 前端依赖
└── README.md
```

### 添加新算法

在 `src-tauri/src/prediction.rs` 中添加新的预测算法函数，然后在 `get_available_algorithms` 中注册。

### 数据源扩展

修改 `src-tauri/src/lottery_api.rs` 中的 `LotteryAPI` 类来支持更多数据源。

## ⚖️ 免责声明

本应用仅用于娱乐和学习目的，彩票号码预测存在随机性，不保证中奖。请理性购彩，量力而行。

## 📝 许可证

MIT License
