//! 里程碑 3（M3）：选区 + 变换 功能演示
//!
//! 画布大小：320×320
//!
//! 运行方式：
//!   cargo run --example m3_demo
//!
//! 演示内容：
//!   - M1: 画布/像素/保存/撤销
//!   - M2: 洪水填充/直线/矩形/圆形/调色板
//!   - M3: 选区(矩形/魔棒/套索/布尔运算) + 变换(翻转/旋转/裁剪/缩放)

use endless_painter::canvas::Color;
use endless_painter::session::Session;

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   Endless Painter — 里程碑 3 功能演示 (320×320)     ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    let out_dir = std::env::current_dir()
        .unwrap()
        .join("examples/output");
    let _ = std::fs::create_dir_all(&out_dir);

    // ── 调色板 ──────────────────────────────────────────────
    let sky_blue   = Color::new(100, 180, 255, 255);
    let grass      = Color::new(80, 180, 60, 255);
    let sun_yellow = Color::new(255, 220, 60, 255);
    let red        = Color::new(230, 50, 30, 255);
    let white      = Color::WHITE;
    let dark_brown = Color::new(80, 40, 20, 255);
    let roof_red   = Color::new(200, 50, 30, 255);
    let window_clr = Color::new(200, 230, 255, 255);
    let purple     = Color::new(150, 50, 220, 255);
    let orange     = Color::new(255, 140, 30, 255);

    // ============================================================
    // 1. 创建会话 + 绘制场景
    // ============================================================
    println!("━━━ [1] 创建画布 320×320 + 绘制场景 ━━━");

    let mut s = Session::new("m3-demo".into(), 320, 320, Color::TRANSPARENT).unwrap();

    // 天空背景
    s.draw_rect(0, 0, 320, 200, sky_blue, true).unwrap();
    // 草地
    s.draw_rect(0, 200, 320, 120, grass, true).unwrap();
    // 地平线
    s.draw_line(0, 200, 319, 200, Color::new(50, 140, 40, 255)).unwrap();

    // 太阳
    s.draw_circle(60, 50, 40, sun_yellow, true).unwrap();
    // 太阳光芒
    for i in 0..12 {
        let angle = i as f64 * std::f64::consts::PI / 6.0;
        let sx = (60.0 + angle.cos() * 52.0) as u32;
        let sy = (50.0 + angle.sin() * 52.0) as u32;
        let ex = (60.0 + angle.cos() * 34.0) as u32;
        let ey = (50.0 + angle.sin() * 34.0) as u32;
        let _ = s.draw_line(sx, sy, ex, ey, sun_yellow);
    }

    // 云朵
    for &(nx, ny) in &[(180, 40), (200, 35), (190, 45), (195, 50), (220, 55)] {
        s.set_pixel(nx, ny, white).unwrap();
    }
    for &(nx, ny) in &[(240, 30), (255, 28), (248, 35), (260, 38), (250, 42)] {
        s.set_pixel(nx, ny, white).unwrap();
    }

    // 房子
    s.draw_rect(200, 150, 80, 50, dark_brown, true).unwrap();  // 房体
    // 屋顶（三角形用像素画）
    for i in 0..50_i32 {
        let roof_w = 90 + i * 2;
        if 200 - i - 50 >= 0 {
            for dx in 0..roof_w {
                let rx = (195 + dx - i) as u32;
                let ry = (150 - i) as u32;
                if rx < 320 && ry < 320 {
                    s.set_pixel(rx, ry, roof_red).unwrap();
                }
            }
        }
    }
    // 门
    s.draw_rect(228, 180, 20, 20, dark_brown, true).unwrap();
    s.draw_rect(228, 180, 20, 20, Color::new(60, 30, 10, 255), false).unwrap();
    // 窗户
    s.draw_rect(210, 160, 14, 14, window_clr, true).unwrap();
    s.draw_rect(210, 160, 14, 14, dark_brown, false).unwrap();
    s.draw_rect(252, 160, 14, 14, window_clr, true).unwrap();
    s.draw_rect(252, 160, 14, 14, dark_brown, false).unwrap();
    // 窗框十字
    s.draw_line(217, 160, 217, 174, dark_brown).unwrap();
    s.draw_line(210, 167, 224, 167, dark_brown).unwrap();
    s.draw_line(259, 160, 259, 174, dark_brown).unwrap();
    s.draw_line(252, 167, 266, 167, dark_brown).unwrap();

    // 树木
    draw_tree(&mut s, 100, 180, 20);
    draw_tree(&mut s, 140, 190, 16);
    draw_tree(&mut s, 290, 170, 24);

    // 花
    for &(px, py) in &[(70, 230), (120, 240), (250, 220), (270, 235), (310, 225)] {
        s.draw_circle(px, py, 3, red, true).unwrap();
    }
    for &(px, py) in &[(55, 240), (110, 250), (260, 210), (300, 240)] {
        s.draw_circle(px, py, 3, orange, true).unwrap();
    }

    // ============================================================
    // 2. 选区操作 — 魔棒选区 + 选区填充
    // ============================================================
    println!("\n━━━ [2] 选区操作 — 魔棒选区天空区域 ━━━");

    // 用魔棒选中天空
    let sky_pixels = s.select_magic_wand(160, 10, 5).unwrap();
    println!("  魔棒(160,10) tolerance=5 → 选中 {sky_pixels} 像素");

    // 在选区内继续画云朵（只影响选区内的像素）
    let extra_clouds = s.draw_circle(160, 30, 15, white, true).unwrap();
    println!("  在选区内画云朵 → {extra_clouds} 像素（仅限于选区）");

    s.deselect();
    println!("  取消选区");

    // ============================================================
    // 3. 选区操作 — 矩形选区 + 选区内部绘制
    // ============================================================
    println!("\n━━━ [3] 选区操作 — 矩形选区约束绘图 ━━━");

    // 在地面部分选中一块矩形
    let ground_pixels = s.select_rect(20, 240, 120, 60).unwrap();
    println!("  select_rect(20,240,120,60) → {ground_pixels} 像素");

    // 在选区内画圆（会被选区裁剪）
    let purple_count = s.draw_circle(80, 268, 50, purple, false).unwrap();
    println!("  在选区内画圆 → {purple_count} 像素（受选区裁剪）");

    // 在选区内画线
    let line_count = s.draw_line(20, 240, 139, 268, white).unwrap();
    println!("  在选区内画对角线 → {line_count} 像素（受选区裁剪）");

    s.deselect();

    // ============================================================
    // 4. 选区操作 — 套索选区 + 填充
    // ============================================================
    println!("\n━━━ [4] 选区操作 — 套索选区房子区域 ━━━");

    // 用套索选中房子附近
    let lasso_pts = &[
        (190u32, 100), (280, 100), (290, 170), (295, 200),
        (270, 210), (190, 205)
    ];
    let lasso_count = s.select_lasso(lasso_pts);
    println!("  套索选区 {lasso_pts:?} → {lasso_count} 像素");

    // 在选区内画矩形（部分会被裁掉）
    let fence_count = s.draw_rect(185, 200, 100, 10, dark_brown, true).unwrap();
    println!("  选区内画栅栏 → {fence_count} 像素");

    s.deselect();

    // ============================================================
    // 5. 选区操作 — 布尔运算
    // ============================================================
    println!("\n━━━ [5] 选区操作 — 布尔运算 ━━━");

    s.select_rect(40, 280, 100, 30).unwrap();
    println!("  初始选区: 矩形(40,280,100,30)");

    s.modify_selection(80, 270, 80, 50, "union").unwrap();
    println!("  + union(80,270,80,50) → {} 像素", s.selection_info());

    s.modify_selection(50, 285, 40, 20, "subtract").unwrap();
    println!("  - subtract(50,285,40,20) → {} 像素", s.selection_info());

    // 在最终选区内填充图案
    let pts_in_sel = s.draw_rect(30, 275, 110, 40, orange, true).unwrap();
    println!("  最终选区内填充 → {pts_in_sel} 像素");
    s.deselect();

    // ── 保存阶段 1 结果 ──
    save_and_verify(&s, &out_dir, "m3_stage1_scene.png", "阶段1：场景+选区绘制");

    // ============================================================
    // 6. 选区操作 — 全选 → 反转 → 绘制（反选填充）
    // ============================================================
    println!("\n━━━ [6] 选区操作 — 全选/反选 ━━━");

    // 选中太阳区域
    s.select_rect(20, 10, 80, 80).unwrap();
    println!("  选中太阳区域: {} 像素", s.selection_info());

    s.invert_selection().unwrap();
    println!("  反转选区: {} 像素（除太阳外全选）", s.selection_info());

    // 在反选区域填充半透明边栏（只在太阳以外的区域生效）
    s.draw_rect(0, 0, 320, 320, Color::new(0, 0, 0, 40), false).unwrap();
    println!("  反选区域画边框 — 太阳区域不受影响");

    s.deselect();

    // 保存
    save_and_verify(&s, &out_dir, "m3_stage2_selection.png", "阶段2：选区操作");

    // ============================================================
    // 7. 变换 — 水平翻转
    // ============================================================
    println!("\n━━━ [7] 变换 — 水平翻转 ━━━");

    s.flip_horizontal().unwrap();
    println!("  ✅ 水平翻转完成 (320×320)");

    save_and_verify(&s, &out_dir, "m3_stage3_flip_h.png", "阶段3：水平翻转");

    // ============================================================
    // 8. 变换 — 垂直翻转
    // ============================================================
    println!("\n━━━ [8] 变换 — 垂直翻转 ━━━");

    s.flip_vertical().unwrap();
    println!("  ✅ 垂直翻转完成 (320×320)");

    save_and_verify(&s, &out_dir, "m3_stage4_flip_v.png", "阶段4：垂直翻转");

    // ============================================================
    // 9. 变换 — 旋转 (翻转回正常)
    // ============================================================
    println!("\n━━━ [9] 变换 — 旋转 180°（恢复方向） ━━━");
    s.rotate_canvas(180).unwrap();
    println!("  ✅ 旋转 180° (320×320)");

    save_and_verify(&s, &out_dir, "m3_stage5_rotate.png", "阶段5：旋转180°");

    // ============================================================
    // 10. 变换 — 裁剪
    // ============================================================
    println!("\n━━━ [10] 变换 — 裁剪 ━━━");

    s.crop_canvas(80, 60, 160, 200).unwrap();
    println!("  ✅ 裁剪 (80,60,160×200) → {}×{}",
        s.canvas.width(), s.canvas.height());

    save_and_verify(&s, &out_dir, "m3_stage6_crop.png", "阶段6：裁剪");

    // ============================================================
    // 11. 变换 — 缩放
    // ============================================================
    println!("\n━━━ [11] 变换 — 缩放 ━━━");

    s.scale_canvas(320, 320).unwrap();
    println!("  ✅ 缩放 160×200 → 320×320 (最近邻)");

    save_and_verify(&s, &out_dir, "m3_stage7_scale.png", "阶段7：缩放回 320×320");

    // ============================================================
    // 12. 撤销 / 重做
    // ============================================================
    println!("\n━━━ [12] 撤销 / 重做 ━━━");

    let info = s.history.history_info();
    println!("  历史记录: {} 条 (undo:{} redo:{})",
        info.total_entries, info.undo_count, info.redo_count);

    // 回退 3 步
    for i in 1..=3 {
        let msg = s.undo().unwrap();
        println!("  ↩ undo #{i}: {msg}");
        println!("     canvas: {}×{}", s.canvas.width(), s.canvas.height());
    }

    // 重做 1 步
    let msg = s.redo().unwrap();
    println!("  ↪ redo: {msg}");
    println!("     canvas: {}×{}", s.canvas.width(), s.canvas.height());

    save_and_verify(&s, &out_dir, "m3_stage8_undo_redo.png", "阶段8：撤销3+重做1");

    // ============================================================
    // 13. 选区 + 变换组合 — 深蓝色背景 + 星空
    // ============================================================
    println!("\n━━━ [13] 新建画布 — 星空场景（含选区+变换综合演示） ━━━");

    let mut s2 = Session::new("stars".into(), 320, 320, Color::new(20, 20, 50, 255)).unwrap();

    // 画星星（随机但确定性的位置）
    let star_positions: &[(u32, u32, u8)] = &[
        (50, 40, 255), (120, 60, 200), (200, 30, 255), (280, 50, 180),
        (30, 100, 220), (90, 130, 255), (250, 90, 190), (300, 120, 240),
        (60, 180, 200), (150, 200, 255), (230, 170, 210), (290, 190, 230),
        (100, 250, 255), (180, 280, 200), (260, 260, 255), (40, 290, 220),
        (220, 300, 255), (310, 280, 190), (70, 310, 240), (130, 300, 255),
        (160, 110, 180), (20, 210, 200), (300, 230, 220),
    ];
    for &(sx, sy, brightness) in star_positions {
        let _ = s2.set_pixel(sx, sy, Color::new(brightness, brightness, brightness, 255));
    }

    // 画月亮（用魔棒选中 + 填充）
    s2.draw_circle(240, 80, 30, Color::new(255, 255, 200, 255), true).unwrap();
    // 月亮环形山
    s2.draw_circle(230, 72, 6, Color::new(230, 230, 180, 255), true).unwrap();
    s2.draw_circle(250, 90, 4, Color::new(230, 230, 180, 255), true).unwrap();

    // 魔棒选中月亮
    let moon_px = s2.select_magic_wand(240, 80, 30).unwrap();
    println!("  魔棒选中月亮: {moon_px} 像素");

    // 翻转月亮选区内颜色（替换为暗红，模拟血月）
    s2.draw_circle(240, 80, 30, Color::new(200, 80, 50, 255), true).unwrap();
    println!("  选区内的月亮变血月");

    s2.deselect();

    // 画山脉（矩形选区 + 逐个填充）
    let mut mountain_x: i32 = 0;
    while mountain_x < 320 {
        let mx = mountain_x as u32;
        let h = 30 + (mx * 7 % 60);
        let m_color = Color::new(60, 80, 100, 255);
        let _ = s2.draw_rect(mx, 240 - h, 70, h, m_color, true);
        mountain_x += 60;
    }

    // 用套索选中山脉 + 使用选区画山顶雪
    let mountain_lasso = &[
        (0u32, 240), (80, 210), (150, 230), (200, 200),
        (260, 230), (319, 240), (319, 260), (0, 260),
    ];
    let mt_count = s2.select_lasso(mountain_lasso);
    println!("  套索选中山脉区域: {mt_count} 像素");

    s2.draw_rect(0, 200, 320, 40, Color::new(255, 250, 240, 130), true).unwrap();
    println!("  选区内的雪顶效果");
    s2.deselect();

    // 保存星空
    save_and_verify(&s2, &out_dir, "m3_stage9_stars.png", "阶段9：星空+选区");

    // 旋转星空 90°
    s2.rotate_canvas(90).unwrap();
    save_and_verify(&s2, &out_dir, "m3_stage10_rotate90.png", "阶段10：星空旋转90°");

    // ── 最终汇总 ────────────────────────────────────────────
    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║        M3 演示完成 — 全部功能正常 ✅                  ║");
    println!("╚══════════════════════════════════════════════════════╝");

    println!("\n📦 输出文件 (examples/output/):");
    println!("   m3_stage1_scene.png      — 场景+选区约束绘制");
    println!("   m3_stage2_selection.png  — 全选/反选");
    println!("   m3_stage3_flip_h.png     — 水平翻转");
    println!("   m3_stage4_flip_v.png     — 垂直翻转");
    println!("   m3_stage5_rotate.png     — 旋转180°");
    println!("   m3_stage6_crop.png       — 裁剪 (160×200)");
    println!("   m3_stage7_scale.png      — 缩放回 320×320");
    println!("   m3_stage8_undo_redo.png  — 撤销/重做");
    println!("   m3_stage9_stars.png      — 星空+选区（320×320）");
    println!("   m3_stage10_rotate90.png  — 星空旋转90°");
}

// ── 辅助：画树 ──────────────────────────────────────────────
fn draw_tree(s: &mut Session, x: u32, base_y: u32, height: u32) {
    let brown = Color::new(100, 60, 20, 255);
    let green = Color::new(30, 140, 40, 255);
    let dark_green = Color::new(20, 100, 30, 255);

    // 树干
    let trunk_w = height / 5;
    let trunk_h = height / 2;
    let _ = s.draw_rect(
        x - trunk_w / 2,
        base_y - trunk_h,
        trunk_w,
        trunk_h,
        brown,
        true,
    );

    // 树冠
    let crown_cy = base_y - trunk_h - height / 4;
    let _ = s.draw_circle(x, crown_cy, height / 2, green, true);
    let _ = s.draw_circle(x - height / 4, crown_cy + height / 6, height / 3, green, true);
    let _ = s.draw_circle(x + height / 4, crown_cy + height / 6, height / 3, dark_green, true);
}

// ── 辅助：保存 + 验证 ──────────────────────────────────────
fn save_and_verify(s: &Session, out_dir: &std::path::Path, name: &str, label: &str) {
    let path = out_dir.join(name);
    s.canvas.save_png(&path).unwrap();

    let mut visible = 0usize;
    let w = s.canvas.width();
    let h = s.canvas.height();
    for y in 0..h {
        for x in 0..w {
            if let Ok(c) = s.canvas.get_pixel(x, y) {
                if c.a > 0 { visible += 1; }
            }
        }
    }

    let sel_info = if let Some(ref sel) = s.selection {
        format!(" 选区:{} px", sel.len())
    } else {
        String::from(" 无选区")
    };
    println!("  💾 {label}: {w}×{h}, {visible} visible pixels{sel_info} → {name}");
}
