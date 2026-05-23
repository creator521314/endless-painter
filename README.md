# Endless Painter

<p align="center">
  <b>AI 驱动的像素艺术编辑 MCP Server</b><br>
  <em>让 AI 在本地精雕细琢每一个像素 —— 零成本，零延迟，100% 可控</em>
</p>

---

## 定位

| 对比维度 | PixelLab / AI 生图 | Endless Painter |
|----------|:---:|:---:|
| 生成方式 | 扩散模型推理（云端 GPU） | 程序化逐像素绘制（本地 CPU） |
| 确定性 | ❌ 同 prompt 不同结果 | ✅ 同代码同结果 |
| 控制精度 | 语义级，细节不可控 | **像素级精确控制** |
| 风格一致性 | 靠模型训练分布 | **代码逻辑保证** |
| 成本 | $9-22/月 + credits | **完全免费，本地运行** |
| 离线使用 | 需联网 | ✅ 完全离线 |
| Token 消耗 | 极低（一句 prompt） | 中等（需 AI 编写代码） |

> **TL;DR**：AI 生图模型适合「概念原型 / 快速出图」，Endless Painter 适合「**需要像素级精确控制、确定性输出、程序化批量生成**」的场景。

---

## 功能

以 MCP Server 形式运行，AI Agent 通过 **44 个 MCP 工具** 进行像素级编辑：

| 分类 | 能力 | 工具数 |
|------|------|:---:|
| 🎨 画布与会话 | 创建/加载/保存，会话生命周期管理 | 6 |
| ✏️ 像素绘制 | `set_pixel` / `get_pixel` / `flood_fill` | 2 |
| 📐 几何形状 | 直线 (Bresenham)、矩形、圆形（填充/描边） | 4 |
| 🔲 选区系统 | 矩形/魔棒/套索选区 + 布尔运算 | 7 |
| 🔄 变换 | 缩放/裁剪/翻转/旋转（90° 步进） | 4 |
| 🎭 图层系统 | 增删改排序、透明度、**10 种混合模式**、蒙版 | 14 |
| 🎨 调色板 | RGBA 颜色管理，默认像素风 16 色 | 4 |
| ⏪ 历史 | 多步 Undo/Redo | 3 |

> 完整 API 参考见 [`doc/MCP使用手册.md`](doc/MCP使用手册.md)

---

## 快速开始

### 构建

```bash
# 需要 Rust 1.85+ (edition 2024)
git clone <repo-url> && cd endless-painter
cargo build --release
```

### MCP 客户端配置

**Claude Desktop** (`claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "endless-painter": {
      "command": "/path/to/target/release/endless-painter"
    }
  }
}
```

**CodeBuddy / Cursor**:

```json
{
  "mcpServers": {
    "endless-painter": {
      "command": "cargo",
      "args": ["run", "--release"],
      "cwd": "/path/to/endless-painter"
    }
  }
}
```

### 典型工作流

```
AI Agent                              Endless Painter
   │                                       │
   ├─ create_canvas(320,320) ──────────────┤ → session_id: "abc..."
   ├─ set_pixel(x,y,r,g,b) ────────────────┤ → 逐像素绘制角色
   ├─ draw_circle(cx,cy,r,color,filled) ───┤ → 圆形帽子/眼睛
   ├─ draw_line(x1,y1,x2,y2,color) ────────┤ → 柔和的曲线轮廓
   ├─ flood_fill(x,y,color) ───────────────┤ → 区域着色
   ├─ save_image(sess_id,path) ────────────┤ → 导出 PNG
   └─ close_session(sess_id) ──────────────┤ → 释放资源
```

---

## 示例：冒险家角色（320×320，纯代码绘制）

运行：

```bash
cargo run --example adventurer --release
# 输出: examples/output/adventurer.png
```

![冒险家](examples/output/adventurer.png)

**柔和曲线的实现**：
- `draw_circle` 大量使用圆形替代矩形（面、手臂、帽子、靴子、腰带）
- 自定义圆弧逐像素绘制（`draw_arc_points`）
- 正弦波曲线（围巾飘带 `draw_wave`）
- 逐行可变宽度弧形扫描（流线披风）
- **零处** `draw_rect` 硬边 —— 全部用圆和曲线

更多示例：

```bash
cargo run --example wizard --release     # 巫师角色
cargo run --example ironman --release    # 钢铁侠 1024×1024
cargo run --example demo --release       # 基础功能演示
cargo run --example m3_demo --release    # 选区与变换演示
```

---

## 架构

```
main.rs (入口)
  └─ server.rs (MCP Server, 44 个 Tool)
       └─ session.rs (会话管理, HashMap<String, Session>)
            ├─ canvas.rs    (画布模型 + 绘制算法 + 变换)
            ├─ history.rs   (多步 Undo/Redo)
            ├─ selection.rs (选区遮罩 + 魔棒/套索算法)
            ├─ layer.rs     (图层 + 10 种混合模式 + 蒙版合成)
            └─ palette.rs   (调色板管理)
```

| 模块 | 文件 | 行数 | 职责 |
|------|------|:---:|------|
| MCP Server | `src/server.rs` | ~1630 | 44 个 Tool 注册与 JSON-RPC 实现 |
| 会话管理 | `src/session.rs` | ~1530 | Session + SessionManager 编排层 |
| 画布模型 | `src/canvas.rs` | ~450 | Color/Canvas + 绘制算法 + 变换 |
| 图层系统 | `src/layer.rs` | ~220 | Layer/BlendMode/LayersState + 合成 |
| 选区系统 | `src/selection.rs` | ~280 | 布尔遮罩 + 魔棒 BFS + 套索 ray-casting |
| 撤销历史 | `src/history.rs` | ~120 | 多步 undo/redo + 图层状态快照 |
| 调色板 | `src/palette.rs` | ~80 | 索引颜色表 |
| 错误类型 | `src/error.rs` | ~40 | 统一 `PainterError` 枚举 |

**数据流**：

```
draw_circle(cx,cy,r,color)
        │
        ▼
┌─ session.rs ───────────────────────────┐
│ 1. 检查选区 (is_editable)              │
│ 2. 写入 layers[active_layer].canvas    │
│ 3. recomposite() → 合成所有可见图层    │
│ 4. record_state() → snapshot 入历史栈  │
└────────────────────────────────────────┘
        │
        ▼
   用户看到更新后的合成画布
```

---

## 测试

```bash
cargo test                    # 全部: 105 单元 + 23 集成
cargo test --lib              # 仅单元测试
cargo test --test integration_test  # 仅集成测试
bash verify_m1.sh             # 里程碑 1 验证脚本
```

| 测试类型 | 数量 | 结果 |
|----------|:---:|:---:|
| 单元测试 (`src/`) | 105 | ✅ 全部通过 |
| 集成测试 (`tests/`) | 23 | ✅ 全部通过 |

所有集成测试覆盖真实工作流：`create_canvas → draw → select → transform → layer → undo/redo → save`

---

## 依赖

| Crate | 用途 |
|-------|------|
| [`rmcp`](https://crates.io/crates/rmcp) | MCP Server 框架 (stdio + 宏 API) |
| [`tokio`](https://crates.io/crates/tokio) | 异步运行时 |
| [`image`](https://crates.io/crates/image) | PNG 读写 |
| [`serde`](https://crates.io/crates/serde) / `serde_json` | 序列化 |
| [`schemars`](https://crates.io/crates/schemars) | JSON Schema 自动生成 |
| [`uuid`](https://crates.io/crates/uuid) | 会话 ID v4 |
| [`tracing`](https://crates.io/crates/tracing) | 诊断日志 (stderr) |

---

## 开发状态

| 里程碑 | 内容 | 状态 |
|:---:|------|:---:|
| M1 | 核心基础：MCP 框架 / 画布 / PNG I/O / Undo-Redo | ✅ |
| M2 | 绘制与颜色：Flood Fill / 直线 / 矩形 / 圆形 / 调色板 | ✅ |
| M3 | 选区与变换：魔棒 / 套索 / 选区运算 / 缩放 / 裁剪 / 翻转 / 旋转 | ✅ |
| M4 | 图层系统：图层栈 / 不透明度 / 10 种混合模式 / 蒙版 / 合并 | ✅ |
| M5 | 动画：多帧管理 / 帧速率 / 精灵表导出 | ⏳ |

详细记录见 [`doc/开发日志.md`](doc/开发日志.md)

---

## License

MIT
