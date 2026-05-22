# Endless Painter — MCP Server 使用手册

> 面向 AI Agent 的像素素材编辑工具，基于 Rust 实现，通过 MCP (Model Context Protocol) stdio 协议交互。

**版本**: 0.1.0 | **里程碑**: M1 核心基础 ✅ M2 绘制与颜色 ✅ | **最后更新**: 2026-05-23

---

## 目录

1. [快速开始](#1-快速开始)
2. [核心概念](#2-核心概念)
3. [工具参考](#3-工具参考)
   - [画布与会话](#31-画布与会话)
   - [像素操作](#32-像素操作)
   - [绘制工具](#33-绘制工具-m2)
   - [调色板工具](#34-调色板工具-m2)
   - [历史操作](#35-历史操作)
4. [典型工作流](#4-典型工作流)
5. [错误码](#5-错误码)
6. [环境变量](#6-环境变量)
7. [后续里程碑规划](#7-后续里程碑规划)

---

## 1. 快速开始

### 1.1 构建

```bash
# 克隆项目
git clone <repo-url>
cd endless-painter

# 构建 release 版本
cargo build --release

# 可执行文件位于
ls -lh target/release/endless-painter
```

**依赖**：Rust 1.85+ (edition 2024)

### 1.2 MCP 客户端配置

#### Claude Desktop

编辑 `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS)：

```json
{
  "mcpServers": {
    "endless-painter": {
      "command": "/path/to/target/release/endless-painter",
      "args": []
    }
  }
}
```

#### Claude Code / CodeBuddy

在对应 MCP 配置中添加：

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

#### 验证服务是否正常

启动后 stderr 应输出：

```
INFO endless_painter: Endless Painter MCP server starting...
INFO endless_painter: Server running. Waiting for client connections...
```

---

## 2. 核心概念

### 2.1 会话 (Session)

所有编辑操作都在**会话 (Session)** 中进行。会话由服务端管理，通过 `session_id`（UUID v4 字符串）标识。

```
                    ┌──────────────────────┐
                    │   EndlessPainter     │
                    │       Server         │
                    └──────┬───────────────┘
                           │
            ┌──────────────┼──────────────┐
            │              │              │
       ┌────┴────┐   ┌────┴────┐   ┌────┴────┐
       │ Session │   │ Session │   │ Session │
       │  abc123 │   │  def456 │   │  ghi789 │
       │ 16×16   │   │ 32×32   │   │  8×8    │
       │  ┌──┐   │   │         │   │         │
       │  │🖼️│   │   │  ...    │   │  ...    │
       │  └──┘   │   │         │   │         │
       └─────────┘   └─────────┘   └─────────┘
```

**生命周期**：

```
create_canvas / load_image
        │
        ├──→ set_pixel / get_pixel / undo / redo ...
        │
        ├──→ save_image ──→ 导出为 PNG
        │
        └──→ close_session ──→ 释放资源
```

**关键属性**：
- `dirty` — 标记是否有未保存的修改
- `pixel_count` — 总像素数 `width × height`
- `elapsed_secs` — 会话已存活秒数

### 2.2 颜色 (Color)

使用 RGBA 模型，每通道 8 位（0–255）。

| 通道 | 含义 | 示例值 |
|------|------|--------|
| `r` | 红色 Red | 0–255 |
| `g` | 绿色 Green | 0–255 |
| `b` | 蓝色 Blue | 0–255 |
| `a` | 透明度 Alpha | 0 = 全透明，255 = 不透明 |

**预设颜色常量**：

| 常量 | RGBA |
|------|------|
| `WHITE` | (255, 255, 255, 255) |
| `BLACK` | (0, 0, 0, 255) |
| `TRANSPARENT` | (0, 0, 0, 0) |

### 2.3 历史 (History)

每次 `set_pixel` 操作自动记录画布完整快照，支持多步撤销/重做。

```
 E0 ──→ E1 ──→ E2 ──→ E3 ──→ E4
  ↑                           ↑
 oldest                    newest
 (不可撤销)                (当前位置)
         ← undo    redo →

当前在 E4 位置:
  undo_available = 4   (可回退到 E0)
  redo_available = 0   (已在最新)
```

**无固定上限**，依赖可用内存。

---

## 3. 工具参考

> 以下 schema 由 `schemars` 自动生成，参数名和类型与 MCP 工具定义完全一致。

---

### 3.1 画布与会话

#### `create_canvas`

创建新画布并返回编辑会话。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `width` | u32 | ✅ | — | 画布宽度（像素） |
| `height` | u32 | ✅ | — | 画布高度（像素） |
| `r` | u8 | ❌ | 255 | 背景红色通道 |
| `g` | u8 | ❌ | 0 | 背景绿色通道 |
| `b` | u8 | ❌ | 0 | 背景蓝色通道 |
| `a` | u8 | ❌ | 255 | 背景透明度 |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "width": 16,
  "height": 16,
  "message": "Canvas created: 16x16, background rgba(255,0,0,255)"
}
```

**示例**：

```json
// 创建 16×16 透明画布
{ "width": 16, "height": 16, "r": 0, "g": 0, "b": 0, "a": 0 }

// 创建 32×32 白色画布（省略即默认白色）
{ "width": 32, "height": 32 }
```

---

#### `load_image`

从 PNG 文件加载为画布并创建编辑会话。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `file_path` | string | ✅ | PNG 文件路径（绝对或相对） |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "width": 64,
  "height": 64,
  "file": "/path/to/input.png",
  "message": "Image loaded: 64x64"
}
```

**示例**：
```json
{ "file_path": "/Users/me/sprites/hero.png" }
```

---

#### `save_image`

将会话画布导出为 PNG 文件。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `file_path` | string | ✅ | 输出路径（PNG 格式） |

**返回值**：
```
Saved session 'a1b2c3d4-...' to '/output/sprite.png' (16x16)
```

**注意**：保存后 `dirty` 标记自动清除，关闭会话时不再提示未保存。

**示例**：
```json
{ "session_id": "a1b2c3d4-...", "file_path": "/output/result.png" }
```

---

#### `create_session`

`create_canvas` 的别名，参数和返回值完全一致。

---

#### `close_session`

关闭并移除一个编辑会话，释放其所有资源。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```
Session 'a1b2c3d4-...' closed
```

如果有关闭前未保存的修改：
```
Session 'a1b2c3d4-...' closed (WARNING: unsaved changes lost)
```

**示例**：
```json
{ "session_id": "a1b2c3d4-..." }
```

---

#### `get_session_info`

查询会话的完整状态信息。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "width": 16,
  "height": 16,
  "pixel_count": 256,
  "dirty": true,
  "history_total": 10,
  "undo_available": 9,
  "redo_available": 0,
  "undo_descriptions": ["set pixel (3, 5)", "set pixel (4, 5)", "..."],
  "redo_descriptions": [],
  "elapsed_secs": 42
}
```

**使用场景**：
- 在开始绘制前了解画布状态
- 在撤销/重做前判断可用步数
- 决定是否需要保存再关闭

---

### 3.2 像素操作

#### `set_pixel`

设置单个像素颜色，自动记录历史（可撤销）。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `x` | u32 | ✅ | — | X 坐标（左上角原点） |
| `y` | u32 | ✅ | — | Y 坐标（左上角原点） |
| `r` | u8 | ✅ | — | 红色通道 |
| `g` | u8 | ✅ | — | 绿色通道 |
| `b` | u8 | ✅ | — | 蓝色通道 |
| `a` | u8 | ❌ | 255 | 透明度 |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "x": 5,
  "y": 3,
  "r": 255, "g": 0, "b": 0, "a": 255
}
```

**错误**：坐标越界 → `Coordinates out of bounds: (x, y) for canvas (w×h)`

**示例**：

```json
// 在 (5,3) 设置红色像素
{ "session_id": "a1b2c3d4-...", "x": 5, "y": 3, "r": 255, "g": 0, "b": 0 }

// 在 (10,10) 设置半透明蓝色像素
{ "session_id": "a1b2c3d4-...", "x": 10, "y": 10, "r": 0, "g": 0, "b": 255, "a": 128 }
```

---

#### `get_pixel`

读取单个像素的 RGBA 颜色。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `x` | u32 | ✅ | X 坐标 |
| `y` | u32 | ✅ | Y 坐标 |

**返回值**：
```json
{ "r": 255, "g": 128, "b": 64, "a": 255 }
```

---

### 3.3 绘制工具 (M2)

#### `flood_fill`

区域填充（4-连通），从指定点出发替换所有连续同色像素。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `x` | u32 | ✅ | — | 起点 X 坐标 |
| `y` | u32 | ✅ | — | 起点 Y 坐标 |
| `r` | u8 | ✅ | — | 填充红色通道 |
| `g` | u8 | ✅ | — | 填充绿色通道 |
| `b` | u8 | ✅ | — | 填充蓝色通道 |
| `a` | u8 | ❌ | 255 | 填充透明度 |

**返回值**：
```json
{
  "session_id": "abc123...",
  "pixels_filled": 256,
  "message": "Flood filled 256 pixels"
}
```

**注意**：目标色与填充色相同时返回 `pixels_filled: 0`，不记录历史。

**示例**：
```json
// 从 (5,5) 开始用红色填充 16×16 画布
{ "session_id": "abc123...", "x": 5, "y": 5, "r": 255, "g": 0, "b": 0 }
```

---

#### `draw_line`

Bresenham 直线算法。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `x1` | u32 | ✅ | — | 起点 X |
| `y1` | u32 | ✅ | — | 起点 Y |
| `x2` | u32 | ✅ | — | 终点 X |
| `y2` | u32 | ✅ | — | 终点 Y |
| `r` | u8 | ✅ | — | 红色通道 |
| `g` | u8 | ✅ | — | 绿色通道 |
| `b` | u8 | ✅ | — | 蓝色通道 |
| `a` | u8 | ❌ | 255 | 透明度 |

**返回值**：
```json
{ "session_id": "abc123...", "pixels_drawn": 16, "message": "Line drawn — 16 pixels" }
```

**示例**：
```json
{ "session_id": "abc123...", "x1": 0, "y1": 0, "x2": 15, "y2": 15, "r": 0, "g": 0, "b": 0 }
```

---

#### `draw_rect`

绘制矩形，支持填充或描边模式。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `x` | u32 | ✅ | — | 左上角 X |
| `y` | u32 | ✅ | — | 左上角 Y |
| `width` | u32 | ✅ | — | 宽度 |
| `height` | u32 | ✅ | — | 高度 |
| `r` | u8 | ✅ | — | 红色通道 |
| `g` | u8 | ✅ | — | 绿色通道 |
| `b` | u8 | ✅ | — | 蓝色通道 |
| `a` | u8 | ❌ | 255 | 透明度 |
| `filled` | bool | ❌ | false | true=填充, false=描边(1px) |

**返回值**：
```json
{ "session_id": "abc123...", "pixels_drawn": 64, "message": "Rectangle [filled] — 64 pixels" }
```

**示例**：
```json
// 填充矩形
{ "session_id": "...", "x": 2, "y": 2, "width": 4, "height": 4, "r": 255, "g": 0, "b": 0, "filled": true }

// 描边矩形边框
{ "session_id": "...", "x": 0, "y": 0, "width": 16, "height": 16, "r": 0, "g": 0, "b": 0, "filled": false }
```

---

#### `draw_circle`

绘制圆形/椭圆（圆心+半径），支持填充或描边模式。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `cx` | u32 | ✅ | — | 圆心 X |
| `cy` | u32 | ✅ | — | 圆心 Y |
| `radius` | u32 | ✅ | — | 半径（像素） |
| `r` | u8 | ✅ | — | 红色通道 |
| `g` | u8 | ✅ | — | 绿色通道 |
| `b` | u8 | ✅ | — | 蓝色通道 |
| `a` | u8 | ❌ | 255 | 透明度 |
| `filled` | bool | ❌ | false | true=填充, false=描边 |

**返回值**：
```json
{ "session_id": "abc123...", "pixels_drawn": 28, "message": "Circle [stroke] — 28 pixels" }
```

**示例**：
```json
// 填充实心圆
{ "session_id": "...", "cx": 8, "cy": 8, "radius": 3, "r": 255, "g": 255, "b": 0, "filled": true }

// 描边圆环
{ "session_id": "...", "cx": 16, "cy": 16, "radius": 5, "r": 0, "g": 0, "b": 0, "filled": false }
```

---

### 3.4 调色板工具 (M2)

#### `get_palette`

获取会话的完整调色板（颜色列表及索引）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```json
{
  "session_id": "abc123...",
  "palette_name": "Default Pixel Art",
  "color_count": 16,
  "colors": [
    { "index": 0, "r": 0, "g": 0, "b": 0, "a": 255 },
    { "index": 1, "r": 255, "g": 255, "b": 255, "a": 255 },
    { "index": 2, "r": 255, "g": 0, "b": 0, "a": 255 }
  ]
}
```

---

#### `add_palette_color`

向调色板追加一个新颜色，返回其索引。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `r` | u8 | ✅ | — | 红色通道 |
| `g` | u8 | ✅ | — | 绿色通道 |
| `b` | u8 | ✅ | — | 蓝色通道 |
| `a` | u8 | ❌ | 255 | 透明度 |

**返回值**：
```json
{ "session_id": "abc123...", "index": 5, "r": 128, "g": 0, "b": 255, "a": 255, "palette_size": 6 }
```

---

#### `remove_palette_color`

从调色板中移除指定索引的颜色。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 要删除的颜色索引（0-based） |

**错误**：索引越界 → `Palette index out of range`

---

#### `set_palette_color`

修改调色板中指定索引的颜色值。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `index` | usize | ✅ | — | 要修改的颜色索引 |
| `r` | u8 | ✅ | — | 新红色通道 |
| `g` | u8 | ✅ | — | 新绿色通道 |
| `b` | u8 | ✅ | — | 新蓝色通道 |
| `a` | u8 | ❌ | 255 | 新透明度 |

**返回值**：
```
Palette color 3 updated
```

---

### 3.5 历史操作

#### `undo`

撤销上一步操作，恢复画布到之前状态。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "message": "Undo: restored previous state",
  "undo_remaining": 5,
  "redo_available": 1
}
```

**错误**：无历史可撤销 → `Nothing to undo`

---

#### `redo`

重做上一步被撤销的操作。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```json
{
  "session_id": "a1b2c3d4-...",
  "message": "Redo: restored next state",
  "undo_available": 6,
  "redo_remaining": 0
}
```

**错误**：无历史可重做 → `Nothing to redo`

---

#### `get_history`

查询会话的操作历史明细。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：
```json
{
  "total_entries": 5,
  "undo_count": 4,
  "redo_count": 0,
  "undo_descriptions": [
    "create canvas 16x16",
    "set pixel (0, 0)",
    "set pixel (1, 1)",
    "set pixel (2, 2)"
  ],
  "redo_descriptions": []
}
```

---

## 4. 典型工作流

### 工作流 A：从零绘制并导出

```
步骤 1: create_canvas { "width": 16, "height": 16, "r": 0, "g": 0, "b": 0, "a": 0 }
  → session_id: "abc123..."

步骤 2: set_pixel { "session_id": "abc123...", "x": 8, "y": 8, "r": 255, "g": 0, "b": 0 }
步骤 3: set_pixel { "session_id": "abc123...", "x": 8, "y": 9, "r": 255, "g": 0, "b": 0 }
步骤 4: set_pixel { "session_id": "abc123...", "x": 9, "y": 8, "r": 255, "g": 0, "b": 0 }
步骤 5: set_pixel { "session_id": "abc123...", "x": 9, "y": 9, "r": 255, "g": 0, "b": 0 }
        （绘制了一个 2×2 红色方块）

步骤 6: get_session_info { "session_id": "abc123..." }
  → { "dirty": true, "undo_available": 4, ... }

步骤 7: undo { "session_id": "abc123..." }
  → undo_remaining: 3, redo_available: 1

步骤 8: redo { "session_id": "abc123..." }
  → undo_available: 4, redo_remaining: 0

步骤 9: save_image { "session_id": "abc123...", "file_path": "/output/red_square.png" }
  → Saved session 'abc123...' to '/output/red_square.png' (16x16)

步骤 10: close_session { "session_id": "abc123..." }
  → Session 'abc123...' closed
```

### 工作流 B：加载已有图片并修改

```
步骤 1: load_image { "file_path": "/sprites/original.png" }
  → session_id: "def456...", width: 32, height: 32

步骤 2: get_pixel { "session_id": "def456...", "x": 0, "y": 0 }
  → { "r": 0, "g": 0, "b": 0, "a": 255 }

步骤 3: set_pixel { "session_id": "def456...", "x": 0, "y": 0, "r": 255, "g": 255, "b": 255 }
        （将左上角改为白色）

步骤 4: save_image { "session_id": "def456...", "file_path": "/sprites/modified.png" }

步骤 5: close_session { "session_id": "def456..." }
```

### 工作流 C：多会话管理

```
步骤 1: create_canvas { "width": 16, "height": 16 }
  → session_id: "aaa-111"

步骤 2: create_canvas { "width": 32, "height": 32 }
  → session_id: "bbb-222"

步骤 3: load_image { "file_path": "/sprites/ref.png" }
  → session_id: "ccc-333"

步骤 4: set_pixel { "session_id": "aaa-111", "x": 0, "y": 0, "r": 255, "g": 0, "b": 0 }

步骤 5: close_session { "session_id": "ccc-333" }
        （不再需要参考图，释放资源）

步骤 6: get_session_info { "session_id": "aaa-111" }
  → { "dirty": true, "elapsed_secs": 120, ... }
        （确认 aaa-111 还有未保存修改）

步骤 7: save_image { "session_id": "aaa-111", "file_path": "/output/aaa.png" }
步骤 8: close_session { "session_id": "aaa-111" }
步骤 9: close_session { "session_id": "bbb-222" }
```

### 工作流 D：Flood Fill 区域着色（M2）

```
步骤 1: create_canvas { "width": 8, "height": 8, "r": 0, "g": 0, "b": 0, "a": 255 }
  → session_id: "fff001..."

步骤 2: draw_rect { "x": 0, "y": 0, "width": 8, "height": 8, "r": 255, "g": 255, "b": 255, "filled": false }
        （白色边框）

步骤 3: flood_fill { "x": 4, "y": 4, "r": 255, "g": 255, "b": 0 }
  → pixels_filled: 36  （内部变为黄色）

步骤 4: undo
  → 边框还在，内部恢复黑色
```

### 工作流 E：几何图形 + 调色板（M2）

```
步骤 1: create_canvas { "width": 16, "height": 16, "r": 255, "g": 255, "b": 255, "a": 255 }
  → session_id: "geo001..."

步骤 2: 构建调色板
  add_palette_color { "r": 255, "g": 0, "b": 0 }        → index 0 (红色)
  add_palette_color { "r": 0, "g": 0, "b": 255 }        → index 1 (蓝色)

步骤 3: 绘制几何图形
  draw_rect { "x": 0, "y": 0, "width": 16, "height": 16, "r": 255, "g": 0, "b": 0, "filled": false }
  draw_circle { "cx": 8, "cy": 8, "radius": 4, "r": 0, "g": 0, "b": 255, "filled": true }
        （红色边框 + 蓝色实心圆）

步骤 4: save_image { "file_path": "/output/logo.png" }
步骤 5: close_session
```

---

## 5. 错误码

所有 MCP 工具错误使用统一错误码 `-32603`（Internal Error），错误消息包含具体原因：

| 错误消息 | 含义 | 常见原因 |
|----------|------|----------|
| `Session not found: <id>` | 会话 ID 无效或已关闭 | 使用了过期 session_id |
| `Coordinates out of bounds: (x,y) for canvas (w×h)` | 坐标超出画布范围 | x ≥ width 或 y ≥ height |
| `Invalid canvas dimensions: W×H (must be > 0)` | 画布尺寸无效 | width 或 height 为 0 |
| `Nothing to undo` | 无可撤销操作 | 已回退到最早状态 |
| `Nothing to redo` | 无可重做操作 | 已在最新状态，或撤销后又有新操作 |
| `IO error: ...` | 文件读写失败 | 路径不存在 / 权限不足 |
| `Image processing error: ...` | 图片处理失败 | 文件损坏 / 格式不支持 |

---

## 6. 环境变量

| 变量 | 说明 | 默认值 |
|------|------|--------|
| `RUST_LOG` | 日志级别过滤 | `info` |

**日志级别**：

```bash
# 只显示错误
RUST_LOG=error cargo run --release

# 显示调试信息
RUST_LOG=debug cargo run --release

# 只显示 endless_painter 模块的日志
RUST_LOG=endless_painter=trace cargo run --release
```

> 所有日志写入 **stderr**，确保 stdout 不受污染（MCP 协议通过 stdin/stdout 通信）。

---

## 7. 后续里程碑规划

| 里程碑 | 内容 | 新增工具数 | 状态 |
|--------|------|-----------|------|
| M1 | 核心基础 | 11 (已完成) | ✅ |
| M2 | 绘制与颜色 | 8 (flood_fill, draw_line, draw_rect, draw_circle, 调色板×4) | ✅ |
| M3 | 选区与变换 | ~10 (矩形/魔棒/套索选区, scale, crop, flip, rotate) | ⏳ |
| M4 | 图层系统 | ~14 (图层增删改排序, 透明度, 混合模式, 蒙版, 调整图层) | ⏳ |
| M5 | 动画 | ~5 (多帧管理, 帧速率, 精灵表导出) | ⏳ |

---

> 本文档随开发进程持续更新。工具签名如有变更，以源码中的 `schemars` schema 为准。
