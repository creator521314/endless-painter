# Endless Painter — MCP Server 使用手册

> 面向 AI Agent 的像素素材编辑工具，基于 Rust 实现，通过 MCP (Model Context Protocol) stdio 协议交互。

**版本**: 0.1.0 | **里程碑**: M1 ✅ M2 ✅ M3 ✅ M4 ✅ | **最后更新**: 2026-05-23

---

## 目录

1. [快速开始](#1-快速开始)
2. [核心概念](#2-核心概念)
3. [工具参考](#3-工具参考)
   - [画布与会话](#31-画布与会话)
   - [像素操作](#32-像素操作)
   - [绘制工具](#33-绘制工具-m2)
   - [选区工具](#34-选区工具-m3)
   - [变换工具](#35-变换工具-m3)
   - [调色板工具](#36-调色板工具-m2)
   - [历史操作](#37-历史操作)
   - [图层工具](#38-图层工具-m4)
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
| `r` | u8 | ❌ | 0 | 背景红色通道 |
| `g` | u8 | ❌ | 0 | 背景绿色通道 |
| `b` | u8 | ❌ | 0 | 背景蓝色通道 |
| `a` | u8 | ❌ | 0 | 背景透明度（0=透明, 255=不透明） |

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
// 创建 16×16 透明画布（省略背景色即默认透明）
{ "width": 16, "height": 16 }

// 创建 32×32 白色画布
{ "width": 32, "height": 32, "r": 255, "g": 255, "b": 255, "a": 255 }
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
  "elapsed_secs": 42,
  "selection_active": false,
  "selection_pixels": 0,
  "layer_count": 3,
  "active_layer": 1,
  "layers": [
    {"index": 0, "name": "Background", "visible": true, "opacity": 1.0, "blend_mode": "normal", "has_mask": false},
    {"index": 1, "name": "Character", "visible": true, "opacity": 1.0, "blend_mode": "normal", "has_mask": false},
    {"index": 2, "name": "Effects", "visible": true, "opacity": 0.5, "blend_mode": "screen", "has_mask": true}
  ]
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

### 3.4 选区工具 (M3)

选区工具用于限定绘制/编辑操作的作用范围。当选区激活时，所有绘制操作（`set_pixel`、`flood_fill`、`draw_line`、`draw_rect`、`draw_circle`）仅在选区内生效，选区外的像素不受影响。

#### `select_rect`

创建矩形选区。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `x` | u32 | ✅ | 选区左上角 X |
| `y` | u32 | ✅ | 选区左上角 Y |
| `width` | u32 | ✅ | 选区宽度 |
| `height` | u32 | ✅ | 选区高度 |

**返回值**：`{ "session_id": "...", "pixels_selected": 256, "message": "..." }`

**示例**：
```json
// 选择画布左上角 4×4 区域
{ "session_id": "abc123...", "x": 0, "y": 0, "width": 4, "height": 4 }
```

---

#### `select_magic_wand`

魔棒选区，基于颜色容差选择连续同色区域。

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `session_id` | string | ✅ | — | 会话 ID |
| `x` | u32 | ✅ | — | 种子点 X |
| `y` | u32 | ✅ | — | 种子点 Y |
| `tolerance` | u8 | ❌ | 0 | 容差（0=精确匹配，越大越宽松） |

**返回值**：`{ "session_id": "...", "pixels_selected": 36, "tolerance": 5, "message": "..." }`

**示例**：
```json
// 从 (5,5) 开始，选择所有与种子颜色差不多的像素
{ "session_id": "abc123...", "x": 5, "y": 5, "tolerance": 10 }
```

---

#### `select_lasso`

套索/多边形选区，通过顶点列表定义选区边界。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `points` | [[u32;2]] | ✅ | 多边形顶点数组，自动闭合 |

**返回值**：`{ "session_id": "...", "pixels_selected": 45, "vertices": 4, "message": "..." }`

**示例**：
```json
// 三角形选区
{ "session_id": "abc123...", "points": [[2,1], [1,5], [5,5]] }
```

---

#### `select_all`

全选画布所有像素。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

---

#### `deselect`

取消当前选区，允许编辑全部像素。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

---

#### `invert_selection`

反转当前选区（选中↔未选中互调）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**错误**：无选区时调用 → `No selection`

---

#### `modify_selection`

使用矩形对当前选区进行布尔运算。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `x` | u32 | ✅ | 矩形左上角 X |
| `y` | u32 | ✅ | 矩形左上角 Y |
| `width` | u32 | ✅ | 矩形宽度 |
| `height` | u32 | ✅ | 矩形高度 |
| `mode` | string | ✅ | 操作模式：`add`、`subtract`、`intersect` |

**示例**：
```json
// 扩展现有选区（增加右侧 8×8 区域）
{ "session_id": "...", "x": 8, "y": 0, "width": 8, "height": 8, "mode": "add" }

// 从选区中减去中间区域
{ "session_id": "...", "x": 4, "y": 4, "width": 8, "height": 8, "mode": "subtract" }
```

---

### 3.5 变换工具 (M3)

变换操作会改变画布尺寸或像素排列。缩放、裁剪、旋转后**选区会被清除**。翻转操作会保留选区并同步变换。

#### `scale`

缩放画布到新尺寸（最近邻采样）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `width` | u32 | ✅ | 新宽度 |
| `height` | u32 | ✅ | 新高度 |

**返回值**：`{ "session_id": "...", "width": 32, "height": 32, "message": "Canvas scaled to 32×32" }`

---

#### `crop`

裁剪画布到指定矩形区域。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `x` | u32 | ✅ | 裁剪区域左上角 X |
| `y` | u32 | ✅ | 裁剪区域左上角 Y |
| `width` | u32 | ✅ | 裁剪宽度 |
| `height` | u32 | ✅ | 裁剪高度 |

---

#### `flip`

翻转画布（水平或垂直）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `direction` | string | ✅ | `horizontal` 或 `vertical`（或简写 `h`/`v`） |

---

#### `rotate`

旋转画布（90°/180°/270° 顺时针）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `degrees` | u32 | ✅ | 旋转角度：`90`、`180` 或 `270` |

**返回值**：`{ "session_id": "...", "degrees": 90, "width": 16, "height": 32, "message": "Canvas rotated 90° — new size 16×32" }`

**注意**：90° 和 270° 旋转会交换宽高。

---

### 3.6 调色板工具 (M2)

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

### 3.7 历史操作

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

### 3.8 图层工具 (M4)

图层系统允许在多个独立画布层上组织像素内容。`Session.canvas` 始终为所有可见图层的合成（composite）结果。支持 10 种混合模式、不透明度控制、和图层蒙版。

**核心概念**：

- **合成画布（Composite Canvas）**：所有绘制工具读取/写入活跃图层，操作后自动重新合成为 `canvas`。保存图像时导出合成后的结果。
- **活跃图层**：`set_pixel`、`flood_fill`、`draw_line` 等绘制操作写入活跃图层。创建画布时自动生成 "Background" 图层。
- **混合模式**：控制当前图层与下方图层的混合方式，逐像素计算。
- **图层蒙版**：可选灰度画布，白色=完全显示，黑色=完全隐藏，中间值为半透明。

#### `create_layer`

在当前活跃图层上方创建新图层。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `name` | string | ❌ | 图层名称，默认自动生成（如 "Layer 1"） |

**返回值**：`{ "session_id": "...", "index": 1, "name": "Layer 1", "layer_count": 2 }`

**示例**：`{ "session_id": "abc123...", "name": "My Layer" }`

---

#### `delete_layer`

删除指定索引的图层。不能删除最后一个图层。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 要删除的图层索引 |

**返回值**：`{ "session_id": "...", "deleted": "Layer 1", "layer_count": 1 }`

**错误**：删除最后一个图层 → `Cannot delete the last layer`

---

#### `duplicate_layer`

复制指定索引的图层，副本插入其上方。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 要复制的图层索引 |

**返回值**：`{ "session_id": "...", "index": 2, "name": "Character copy", "layer_count": 3 }`

---

#### `rename_layer`

重命名指定图层。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |
| `name` | string | ✅ | 新名称 |

**返回值**：`{ "session_id": "...", "index": 0, "new_name": "Sky" }`

---

#### `reorder_layer`

将图层从原索引移动到目标索引（在目标索引之前插入）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `from` | usize | ✅ | 原索引 |
| `to` | usize | ✅ | 目标索引 |

**返回值**：`{ "session_id": "...", "from": 2, "to": 0, "layer_count": 3 }`

---

#### `set_active_layer`

设置活跃图层，后续所有绘制操作将写入该图层。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 要激活的图层索引 |

**返回值**：`{ "session_id": "...", "active_layer": 1, "name": "Character" }`

---

#### `set_layer_opacity`

设置图层的不透明度。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |
| `opacity` | f32 | ✅ | 不透明度 0.0–1.0（0=完全透明，1=完全不透明） |

**返回值**：`{ "session_id": "...", "index": 0, "opacity": 0.5 }`

---

#### `set_layer_visible`

设置图层是否可见。隐藏的图层不参与合成。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |
| `visible` | bool | ✅ | true=可见，false=隐藏 |

**返回值**：`{ "session_id": "...", "index": 0, "visible": false }`

---

#### `set_layer_blend_mode`

设置图层的混合模式。支持 10 种模式：

| 模式名 | 效果 |
|--------|------|
| `normal` | 正常叠加（默认） |
| `darken` | 变暗：取较小通道值 |
| `multiply` | 正片叠底：颜色相乘 |
| `lighten` | 变亮：取较大通道值 |
| `screen` | 滤色：反相相乘再反相 |
| `overlay` | 叠加：混合 multiply 和 screen |
| `hard_light` | 强光：类似硬聚光灯效果 |
| `soft_light` | 柔光：类似柔散光灯效果 |
| `difference` | 差值：颜色相减取绝对值 |
| `exclusion` | 排除：类似 difference 但更柔和 |

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |
| `mode` | string | ✅ | 混合模式名称（大小写不敏感） |

**返回值**：`{ "session_id": "...", "index": 0, "mode": "multiply" }`

---

#### `create_layer_mask`

为指定图层创建白色蒙版（全部可见）。每个图层最多一个蒙版。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |

**返回值**：`{ "session_id": "...", "index": 1, "message": "Mask created for layer 'Character'" }`

---

#### `edit_layer_mask`

编辑图层蒙版像素。白色(255)=可见，黑色(0)=隐藏。蒙版通过亮度值调制图层 alpha 通道。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |
| `x` | u32 | ✅ | X 坐标 |
| `y` | u32 | ✅ | Y 坐标 |
| `r` | u8 | ✅ | 红色通道 |
| `g` | u8 | ✅ | 绿色通道 |
| `b` | u8 | ✅ | 蓝色通道 |

**返回值**：`{ "session_id": "...", "index": 1, "x": 3, "y": 3, "r": 0, "g": 0, "b": 0 }`

**错误**：图层无蒙版 → `Layer has no mask`

**示例**：`{ "session_id": "...", "index": 1, "x": 3, "y": 3, "r": 0, "g": 0, "b": 0 }` — 隐藏 (3,3) 像素

---

#### `remove_layer_mask`

删除指定图层的蒙版。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 图层索引 |

**返回值**：`{ "session_id": "...", "index": 1, "message": "Mask removed from layer 'Effects'" }`

---

#### `merge_layers`

将指定图层向下合并（与下方图层合并为单层）。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `index` | usize | ✅ | 要向下合并的图层索引（必须 ≥ 1） |

**返回值**：`{ "session_id": "...", "merged": "Layer 2 → Background", "layer_count": 2 }`

**错误**：index=0 → `Cannot merge: already at bottom layer`

---

#### `flatten_image`

将所有可见图层拼合为单层 "Background"，保留合成结果。

| 参数 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |

**返回值**：`{ "session_id": "...", "layers_before": 4, "message": "Image flattened to 1 layer" }`

---

## 4. 典型工作流

### 工作流 A：从零绘制并导出

```
步骤 1: create_canvas { "width": 16, "height": 16 }
  → session_id: "abc123..."  （默认透明背景）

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
  → session_id: "fff001..."  （黑色背景）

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

### 工作流 F：选区限制绘制（M3）

```
步骤 1: create_canvas { "width": 10, "height": 10, "r": 255, "g": 255, "b": 255, "a": 255 }
  → session_id: "sel001..."  （白色背景）

步骤 2: select_rect { "session_id": "sel001...", "x": 0, "y": 0, "width": 5, "height": 10 }
  → 选中左半部分（50 像素）

步骤 3: draw_rect { "session_id": "sel001...", "x": 0, "y": 0, "width": 10, "height": 10, "r": 0, "g": 0, "b": 255, "filled": true }
  → 仅左半部分变蓝，右半部分不受影响

步骤 4: deselect { "session_id": "sel001..." }
  → 取消选区，恢复正常编辑
```

### 工作流 G：魔棒 + 旋转变换（M3）

```
步骤 1: create_canvas { "width": 8, "height": 8, "r": 0, "g": 0, "b": 0, "a": 255 }
  → session_id: "wand001..."

步骤 2: draw_rect { "session_id": "wand001...", "x": 2, "y": 2, "width": 4, "height": 4, "r": 255, "g": 0, "b": 0, "filled": true }
  → 绘制红色 4×4 方块

步骤 3: select_magic_wand { "session_id": "wand001...", "x": 3, "y": 3, "tolerance": 0 }
  → 选中红色方块（16 像素）

步骤 4: flood_fill { "session_id": "wand001...", "x": 3, "y": 3, "r": 0, "g": 255, "b": 0 }
  → 仅选区内红色变绿色

步骤 5: rotate { "session_id": "wand001...", "degrees": 90 }
  → 旋转 90°，选区清除
```

### 工作流 H：选区布尔运算 + 裁剪（M3）

```
步骤 1: create_canvas { "width": 16, "height": 16, "r": 255, "g": 255, "b": 255, "a": 255 }
  → session_id: "bool001..."

步骤 2: select_rect { "session_id": "bool001...", "x": 0, "y": 0, "width": 8, "height": 16 }
  → 左半部分（128 像素）

步骤 3: modify_selection { "x": 0, "y": 0, "width": 16, "height": 8, "mode": "add" }
  → 增加上半部分 → L 形选区

步骤 4: modify_selection { "x": 4, "y": 4, "width": 8, "height": 8, "mode": "subtract" }
  → 减去中间区域

步骤 5: draw_rect { "x": 0, "y": 0, "width": 16, "height": 16, "r": 0, "g": 0, "b": 255, "filled": true }
  → 仅选区形状变蓝

步骤 6: crop { "x": 0, "y": 0, "width": 8, "height": 8 }
  → 裁剪到左上角 8×8
```

### 工作流 I：图层分离绘制 + 混合模式（M4）

```
步骤 1: create_canvas { "width": 16, "height": 16, "r": 0, "g": 0, "b": 0, "a": 255 }
  → session_id: "layer001..."  （黑色背景）

步骤 2: create_layer { "session_id": "layer001...", "name": "Stars" }
  → index: 1, layer_count: 2

步骤 3: create_layer { "session_id": "layer001...", "name": "Moon" }
  → index: 2, layer_count: 3

步骤 4: set_active_layer { "session_id": "layer001...", "index": 1 }
  → 在 "Stars" 图层上绘制

步骤 5: 在 "Stars" 图层上散布星星
  set_pixel { "session_id": "layer001...", "x": 2, "y": 2, "r": 255, "g": 255, "b": 0 }
  set_pixel { "session_id": "layer001...", "x": 5, "y": 1, "r": 255, "g": 255, "b": 0 }

步骤 6: set_active_layer { "session_id": "layer001...", "index": 2 }
  → 切换到 "Moon" 图层

步骤 7: draw_circle { "session_id": "layer001...", "cx": 8, "cy": 4, "radius": 3, "r": 255, "g": 255, "b": 200, "filled": true }
  → 在 "Moon" 图层画月亮

步骤 8: set_layer_blend_mode { "session_id": "layer001...", "index": 2, "mode": "screen" }
  → 月亮使用滤色模式，产生发光效果

步骤 9: set_layer_opacity { "session_id": "layer001...", "index": 1, "opacity": 0.7 }
  → 星星略微透明

步骤 10: get_session_info { "session_id": "layer001..." }
  → 查看图层列表确认状态

步骤 11: save_image { "session_id": "layer001...", "file_path": "/output/night_sky.png" }
步骤 12: close_session { "session_id": "layer001..." }
```

### 工作流 J：图层蒙版 + 合并（M4）

```
步骤 1: create_canvas { "width": 8, "height": 8, "r": 255, "g": 255, "b": 255, "a": 255 }
  → session_id: "mask001..." （白色背景）

步骤 2: create_layer { "session_id": "mask001...", "name": "Pattern" }
  → index: 1

步骤 3: set_active_layer { "session_id": "mask001...", "index": 1 }
  → 在 "Pattern" 图层绘制

步骤 4: draw_rect { "session_id": "mask001...", "x": 0, "y": 0, "width": 8, "height": 8, "r": 255, "g": 0, "b": 0, "filled": true }
  → 红色填充

步骤 5: create_layer_mask { "session_id": "mask001...", "index": 1 }
  → 创建蒙版

步骤 6: edit_layer_mask { "session_id": "mask001...", "index": 1, "x": 0, "y": 0, "r": 0, "g": 0, "b": 0 }
  edit_layer_mask { "session_id": "mask001...", "index": 1, "x": 7, "y": 7, "r": 0, "g": 0, "b": 0 }
  → 隐藏两个角 → 产生圆角效果

步骤 7: save_image { "session_id": "mask001...", "file_path": "/output/masked.png" }

步骤 8: merge_layers { "session_id": "mask001...", "index": 1 }
  → 合并 "Pattern" ↓ "Background" → layer_count: 1

步骤 9: save_image { "session_id": "mask001...", "file_path": "/output/merged.png" }

步骤 10: close_session { "session_id": "mask001..." }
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
| `No selection` | 无选区可操作 | 在无选区时调用 `invert_selection` |
| `No selection to modify` | 无选区可修改 | 在无选区时调用 `modify_selection` |
| `IO error: ...` | 文件读写失败 | 路径不存在 / 权限不足 |
| `Image processing error: ...` | 图片处理失败 | 文件损坏 / 格式不支持 |
| `Layer index out of bounds: <i> (total: <n>)` | 图层索引无效 | index ≥ layer_count |
| `Cannot delete the last layer` | 无法删除唯一图层 | 至少保留一个图层 |
| `Cannot merge: at least 2 layers required` | 无法执行合并/拼合 | 图中少于 2 个图层 |
| `Unknown blend mode: "<name>"` | 不支持的混合模式名 | 拼写错误或使用了不存在的模式 |
| `Layer has no mask` | 图层无蒙版 | `edit_layer_mask` / `remove_layer_mask` 时图层未创建蒙版 |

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
| M1 | 核心基础 | 11 | ✅ |
| M2 | 绘制与颜色 | 8 (flood_fill, draw_line, draw_rect, draw_circle, 调色板×4) | ✅ |
| M3 | 选区与变换 | 11 (select_rect, select_magic_wand, select_lasso, select_all, deselect, invert_selection, modify_selection, scale, crop, flip, rotate) | ✅ |
| M4 | 图层系统 | 14 (图层增删改排序, 透明度, 混合模式, 蒙版) | ✅ |
| M5 | 动画 | ~5 (多帧管理, 帧速率, 精灵表导出) | ⏳ |

---

> 本文档随开发进程持续更新。工具签名如有变更，以源码中的 `schemars` schema 为准。
