//! 冒险家 — 320×320 像素艺术
//!
//! 角色特征：柔和曲线线条，无生硬矩形边角。
//!   披风（绿）、头巾头饰、羽毛、围巾（红）、皮甲、
//!   腰带、长裤（深灰蓝）、圆头靴、背包、佩剑。
//!
//! 实现方式：大量使用 draw_circle / 逐点绘制曲线，
//!   避免 draw_rect，使轮廓柔和自然。
//!
//! 运行方式：cargo run --example adventurer --release
//!
//! 输出文件：examples/output/adventurer.png

use endless_painter::canvas::Color;
use endless_painter::session::Session;
use std::f64::consts::PI;

// ── 辅助：绘制一条分段圆形弧线（逐像素） ──
fn draw_arc_points(
    s: &mut Session,
    cx: u32,
    cy: u32,
    r: u32,
    angle_start: f64,
    angle_end: f64,
    color: Color,
) {
    let steps = (r.max(1) as f64 * (angle_end - angle_start).abs() * 4.0) as u32;
    for i in 0..=steps {
        let a = angle_start + (angle_end - angle_start) * i as f64 / steps as f64;
        let x = (cx as f64 + r as f64 * a.cos()).round() as u32;
        let y = (cy as f64 + r as f64 * a.sin()).round() as u32;
        let _ = s.set_pixel(x, y, color);
    }
}

/// 绘制填充扇形（近似，逐行扫描）
fn draw_filled_sector(
    s: &mut Session,
    cx: u32,
    cy: u32,
    r: u32,
    angle_start: f64,
    angle_end: f64,
    color: Color,
) {
    let r2 = (r as i64) * (r as i64);
    let min_y = if cy >= r { cy - r } else { 0 };
    let max_y = (cy + r).min(s.canvas.height() - 1);
    for py in min_y..=max_y {
        let dy = py as i64 - cy as i64;
        let dy2 = dy * dy;
        if dy2 > r2 {
            continue;
        }
        let dx_limit = ((r2 - dy2) as f64).sqrt() as i64;
        let min_x = if cx as i64 >= dx_limit { cx - dx_limit as u32 } else { 0 };
        let max_x = (cx + dx_limit as u32).min(s.canvas.width() - 1);
        for px in min_x..=max_x {
            let dx = px as f64 - cx as f64;
            let dy_f = -(py as f64 - cy as f64); // flip y for math angle
            let mut a = dy_f.atan2(dx);
            if a < 0.0 {
                a += 2.0 * PI;
            }
            let start_norm = ((angle_start % (2.0 * PI)) + 2.0 * PI) % (2.0 * PI);
            let end_norm = ((angle_end % (2.0 * PI)) + 2.0 * PI) % (2.0 * PI);
            let in_sector = if end_norm > start_norm {
                a >= start_norm && a <= end_norm
            } else {
                a >= start_norm || a <= end_norm
            };
            if in_sector {
                let _ = s.set_pixel(px, py, color);
            }
        }
    }
}

/// 绘制波浪线（正弦波，逐像素）
fn draw_wave(
    s: &mut Session,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    amplitude: f64,
    frequency: f64,
    color: Color,
) {
    let dx = x1 as i32 - x0 as i32;
    let dy = y1 as i32 - y0 as i32;
    let dist = ((dx * dx + dy * dy) as f64).sqrt();
    let steps = (dist * 2.0) as u32;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let bx = x0 as f64 + dx as f64 * t;
        let by = y0 as f64 + dy as f64 * t;
        let wx = bx - dy as f64 / dist * (amplitude * (t * frequency * 2.0 * PI).sin());
        let wy = by + dx as f64 / dist * (amplitude * (t * frequency * 2.0 * PI).sin());
        let _ = s.set_pixel(wx.round() as u32, wy.round() as u32, color);
    }
}

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║    Endless Painter — 冒险家 320×320 绘制            ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    let out_dir = std::env::current_dir()
        .unwrap()
        .join("examples/output");
    let _ = std::fs::create_dir_all(&out_dir);

    // ══════════════════════════════════════════════════════
    // 调色板
    // ══════════════════════════════════════════════════════
    let green_cape   = Color::new(60, 140, 70, 255);
    let green_dark   = Color::new(35, 100, 45, 255);
    let green_light  = Color::new(100, 185, 110, 255);
    let hood_inner   = Color::new(80, 155, 85, 255);

    let tunic_brown  = Color::new(160, 120, 60, 255);
    let tunic_dark   = Color::new(120, 80, 30, 255);
    let tunic_light  = Color::new(200, 155, 90, 255);

    let skin          = Color::new(245, 200, 155, 255);
    let skin_shadow   = Color::new(210, 165, 120, 255);
    let skin_highlight = Color::new(255, 225, 190, 255);

    let scarf_red     = Color::new(210, 60, 50, 255);
    let scarf_dark    = Color::new(160, 35, 30, 255);
    let scarf_light   = Color::new(240, 100, 85, 255);

    let pants_blue    = Color::new(70, 85, 105, 255);
    let pants_dark    = Color::new(45, 60, 75, 255);

    let boot_brown    = Color::new(85, 50, 25, 255);
    let boot_dark     = Color::new(60, 30, 10, 255);
    let boot_light    = Color::new(120, 80, 45, 255);

    let gold          = Color::new(220, 180, 50, 255);
    let gold_dark     = Color::new(170, 135, 25, 255);

    let hair_brown    = Color::new(100, 70, 40, 255);
    let hair_dark     = Color::new(70, 45, 20, 255);
    let hair_light    = Color::new(140, 105, 70, 255);

    let eye_white     = Color::WHITE;
    let eye_color     = Color::new(60, 140, 80, 255);
    let black         = Color::BLACK;

    let blade_gray    = Color::new(200, 210, 220, 255);
    let _blade_dark   = Color::new(140, 150, 160, 255);

    let bag_brown     = Color::new(140, 95, 40, 255);
    let bag_dark      = Color::new(100, 65, 20, 255);
    let bag_stitch    = Color::new(190, 145, 85, 255);

    let feather_white = Color::new(235, 235, 240, 255);
    let feather_gray  = Color::new(190, 190, 200, 255);

    // ══════════════════════════════════════════════════════
    // 创建画布（透明背景）
    // ══════════════════════════════════════════════════════
    let mut s = Session::new("adventurer".into(), 320, 320, Color::TRANSPARENT).unwrap();
    println!("画布: 320×320（透明背景）\n");

    // ====================================================
    // 角色中心线参考: cx ≈ 160
    // ====================================================

    // ── 阶段1: 背包（在身体后面） ──
    println!("[1] 绘制背包...");
    // 圆形背包主体
    s.draw_circle(145, 210, 38, bag_brown, true).unwrap();
    s.draw_circle(145, 210, 38, bag_dark, false).unwrap();
    s.draw_circle(145, 210, 35, bag_brown, false).unwrap();
    // 背包盖片（弧形）
    draw_arc_points(&mut s, 145, 210, 32, PI * 0.3, PI * 0.7, bag_dark);
    // 背包系带
    draw_wave(&mut s, 115, 188, 135, 208, 6.0, 3.0, bag_stitch);
    draw_wave(&mut s, 155, 208, 175, 188, 5.0, 2.5, bag_stitch);
    // 包口扣子
    s.draw_circle(145, 185, 5, gold, true).unwrap();
    s.draw_circle(145, 185, 5, gold_dark, false).unwrap();

    // ── 阶段2: 佩剑（背上斜挎） ──
    println!("[2] 绘制佩剑...");
    // 剑柄（在背包右侧上方露出）
    s.draw_circle(110, 150, 6, gold, true).unwrap();
    s.draw_circle(110, 150, 6, gold_dark, false).unwrap();
    // 护手（弧形）
    draw_arc_points(&mut s, 110, 156, 8, PI * 0.9, PI * 1.6, gold);
    draw_arc_points(&mut s, 110, 156, 8, PI * (-0.6), PI * 0.1, gold);
    // 剑柄握把
    for row in 0..22_u32 {
        let wy = 162 + row;
        let col = if row % 4 < 2 { bag_stitch } else { bag_dark };
        s.set_pixel(108, wy, col).unwrap();
        s.set_pixel(109, wy, col).unwrap();
        s.set_pixel(110, wy, col).unwrap();
        s.set_pixel(111, wy, col).unwrap();
        s.set_pixel(112, wy, col).unwrap();
    }
    // 剑鞘末端
    s.draw_circle(110, 184, 5, bag_dark, true).unwrap();
    s.draw_circle(110, 184, 4, gold, true).unwrap();

    // ── 阶段3: 披风/斗篷（背面部分，流线型） ──
    println!("[3] 绘制披风...");
    // 披风主体——使用逐行曲线绘制
    // 从肩部向下展开，每行宽度由曲线决定
    let cape_top = 138u32;
    for row in 0..155_u32 {
        let py = cape_top + row;
        // 宽度随高度变化：上方窄（在肩部），中部展开，底部最宽
        let t = row as f64 / 155.0;
        let half_w = if t < 0.1 {
            30.0 + t * 200.0 // 快速展开
        } else if t < 0.6 {
            50.0 + (t - 0.1) * 60.0 // 缓慢展开
        } else {
            80.0 + (t - 0.6) * 30.0 // 继续展开
        };
        // 左右轻微波浪偏移
        let wave_offset = (t * 3.5 * PI).sin() * 4.0;
        let cx_line = 160.0 + wave_offset;

        let start_x = (cx_line - half_w).round().max(0.0) as u32;
        let end_x = (cx_line + half_w).round().min(319.0) as u32;

        for px in start_x..=end_x {
            // 边缘渐变：中间绿色，边缘深绿
            let dist_to_edge = ((px as f64 - cx_line) / half_w.max(1.0)).abs();
            let col = if dist_to_edge > 0.85 {
                green_dark
            } else if dist_to_edge > 0.65 {
                green_cape
            } else {
                green_light
            };
            let _ = s.set_pixel(px, py, col);
        }
    }
    // 披风底边（曲线轮廓）
    draw_arc_points(&mut s, 140, 290, 80, PI * 0.15, PI * 0.85, green_dark);
    draw_arc_points(&mut s, 100, 288, 45, PI * (-0.3), PI * 0.4, green_dark);
    draw_arc_points(&mut s, 220, 288, 45, PI * 0.6, PI * 1.3, green_dark);

    // ── 阶段4: 腿部/长裤 ──
    println!("[4] 绘制腿部...");
    // 左腿（圆弧轮廓）
    for row in 0..90_u32 {
        let py = 222 + row;
        let t = row as f64 / 90.0;
        let half_w = 16.0 - t * 3.0; // 上宽下窄
        let cx_l = 140.0 + (t * 2.0_f64).sin() * 3.0; // 轻微弯曲
        let lx = (cx_l - half_w).round().max(0.0) as u32;
        let rx = (cx_l + half_w).round().min(319.0) as u32;
        for px in lx..=rx {
            let e = ((px as f64 - cx_l) / half_w.max(1.0)).abs();
            let col = if e > 0.7 { pants_dark } else { pants_blue };
            let _ = s.set_pixel(px, py, col);
        }
        // 右腿
        let cx_r = 180.0 + (t * 2.0_f64).cos() * 2.5;
        let lx_r = (cx_r - half_w).round().max(0.0) as u32;
        let rx_r = (cx_r + half_w).round().min(319.0) as u32;
        for px in lx_r..=rx_r {
            let e = ((px as f64 - cx_r) / half_w.max(1.0)).abs();
            let col = if e > 0.7 { pants_dark } else { pants_blue };
            let _ = s.set_pixel(px, py, col);
        }
    }

    // ── 阶段5: 靴子（圆头，柔和曲线） ──
    println!("[5] 绘制靴子...");
    // 左靴
    s.draw_circle(130, 312, 14, boot_brown, true).unwrap();
    s.draw_circle(130, 312, 14, boot_dark, false).unwrap();
    // 靴筒（从圆头向上）
    for row in 0..22_u32 {
        let py = 290 + row;
        let half_w = 13.0 - row as f64 * 0.15;
        for px in (118 - half_w as u32)..=(142 + half_w as u32).min(319) {
            let e = ((px as f64 - 130.0) / half_w.max(1.0)).abs();
            let col = if e > 0.7 { boot_dark } else { boot_brown };
            let _ = s.set_pixel(px, py, col);
        }
    }
    // 左靴靴口弧线
    draw_arc_points(&mut s, 130, 290, 14, PI, PI * 2.0, boot_light);
    // 左靴装饰缝线
    draw_arc_points(&mut s, 130, 312, 13, PI * 0.5, PI * 1.5, boot_light);

    // 右靴
    s.draw_circle(190, 312, 14, boot_brown, true).unwrap();
    s.draw_circle(190, 312, 14, boot_dark, false).unwrap();
    for row in 0..22_u32 {
        let py = 290 + row;
        let half_w = 13.0 - row as f64 * 0.15;
        for px in (178 - half_w as u32)..=(202 + half_w as u32).min(319) {
            let e = ((px as f64 - 190.0) / half_w.max(1.0)).abs();
            let col = if e > 0.7 { boot_dark } else { boot_brown };
            let _ = s.set_pixel(px, py, col);
        }
    }
    draw_arc_points(&mut s, 190, 290, 14, PI, PI * 2.0, boot_light);
    draw_arc_points(&mut s, 190, 312, 13, PI * 0.5, PI * 1.5, boot_light);

    // ── 阶段6: 身体/皮甲（圆形轮廓，柔和） ──
    println!("[6] 绘制皮甲...");
    // 上身皮甲——上下两个椭圆叠加形成有机形状
    // 胸腔区域
    s.draw_circle(160, 180, 42, tunic_brown, true).unwrap();
    // 下腹收窄
    s.draw_circle(160, 210, 32, tunic_brown, true).unwrap();
    // 皮甲轮廓
    s.draw_circle(160, 180, 42, tunic_dark, false).unwrap();
    s.draw_circle(160, 210, 32, tunic_dark, false).unwrap();
    // 填充衔接处
    for row in 10..20_u32 {
        let py = 195 + row;
        let w = 20 + row;
        for px in (160 - w)..=(160 + w) {
            let _ = s.set_pixel(px, py, tunic_brown);
        }
    }
    // 内侧浅色
    s.draw_circle(160, 180, 36, tunic_light, true).unwrap();
    s.draw_circle(160, 210, 26, tunic_light, true).unwrap();
    for row in 12..18_u32 {
        let py = 197 + row;
        let w = 14 + row;
        for px in (160 - w)..=(160 + w) {
            let _ = s.set_pixel(px, py, tunic_light);
        }
    }

    // 皮甲前胸交叉装饰带（弧形）
    draw_arc_points(&mut s, 160, 175, 35, PI * 0.25, PI * 0.75, tunic_dark);
    draw_arc_points(&mut s, 160, 180, 32, PI * 0.2, PI * 0.8, gold);

    // ── 阶段7: 腰带（弧形自然贴合身体） ──
    println!("[7] 绘制腰带...");
    // 腰带主体——弧形
    draw_filled_sector(&mut s, 160, 220, 37, PI * 0.15, PI * 0.85, bag_brown);
    draw_filled_sector(&mut s, 160, 220, 37, PI * (-0.1), PI * (-0.35), bag_brown);
    // 上方边线
    draw_arc_points(&mut s, 160, 220, 37, PI * 0.1, PI * 0.9, gold);
    // 下方边线
    draw_arc_points(&mut s, 160, 220, 33, PI * 0.1, PI * 0.9, gold);
    // 腰包（左侧，圆形）
    s.draw_circle(118, 220, 14, bag_brown, true).unwrap();
    s.draw_circle(118, 220, 14, bag_dark, false).unwrap();
    // 腰包盖
    draw_arc_points(&mut s, 118, 218, 10, PI * 0.2, PI * 0.8, bag_dark);
    s.draw_circle(118, 212, 3, gold, true).unwrap();
    // 腰包右侧小口袋
    s.draw_circle(205, 220, 10, bag_brown, true).unwrap();
    s.draw_circle(205, 220, 10, bag_dark, false).unwrap();
    s.draw_circle(205, 218, 3, gold, true).unwrap();
    // 腰带扣（中央，圆形大扣）
    s.draw_circle(160, 220, 10, gold, true).unwrap();
    s.draw_circle(160, 220, 10, gold_dark, false).unwrap();
    s.draw_circle(160, 220, 7, gold, true).unwrap();
    s.draw_circle(160, 220, 5, tunic_dark, true).unwrap(); // 扣眼

    // ── 阶段8: 手臂 ──
    println!("[8] 绘制手臂...");
    // 左臂（自然下垂微曲）
    for row in 0..60_u32 {
        let py = 150 + row;
        let half_w = 14.0;
        let cx_a = 110.0 + (row as f64 * 0.02).sin() * 5.0;
        for px in (cx_a - half_w) as u32..=(cx_a + half_w) as u32 {
            let e = ((px as f64 - cx_a) / half_w).abs();
            let col = if e > 0.6 { tunic_dark } else { tunic_brown };
            let _ = s.set_pixel(px, py, col);
        }
    }
    // 左手（圆形拳头）
    s.draw_circle(112, 212, 9, skin, true).unwrap();
    s.draw_circle(112, 212, 9, skin_shadow, false).unwrap();
    // 手指区分
    for i in 0..4_u32 {
        let fx = 108 + i * 4;
        let _ = s.set_pixel(fx, 208, skin_shadow);
        let _ = s.set_pixel(fx, 216, skin_shadow);
    }

    // 右臂（自然下垂微曲）
    for row in 0..60_u32 {
        let py = 150 + row;
        let half_w = 14.0;
        let cx_a = 210.0 + (row as f64 * 0.02 + 1.0).sin() * 5.0;
        for px in (cx_a - half_w) as u32..=(cx_a + half_w) as u32 {
            let e = ((px as f64 - cx_a) / half_w).abs();
            let col = if e > 0.6 { tunic_dark } else { tunic_brown };
            let _ = s.set_pixel(px, py, col);
        }
    }
    // 右手（圆形拳头）
    s.draw_circle(208, 212, 9, skin, true).unwrap();
    s.draw_circle(208, 212, 9, skin_shadow, false).unwrap();
    for i in 0..4_u32 {
        let fx = 204 + i * 4;
        let _ = s.set_pixel(fx, 208, skin_shadow);
        let _ = s.set_pixel(fx, 216, skin_shadow);
    }
    // 右手护腕
    s.draw_circle(210, 205, 11, bag_dark, false).unwrap();

    // ── 阶段9: 围巾（飘逸圆形弧线） ──
    println!("[9] 绘制围巾...");
    // 围巾环颈部分
    draw_arc_points(&mut s, 160, 138, 24, PI * 0.05, PI * 0.95, scarf_red);
    draw_arc_points(&mut s, 160, 138, 22, PI * 0.05, PI * 0.95, scarf_light);
    // 围巾填充（脖围区域）
    for row in 124..=152_u32 {
        let dy = row as f64 - 138.0;
        let r2 = 24.0 * 24.0;
        let max_dx = (r2 - dy * dy).max(0.0).sqrt();
        for px in (160 - max_dx as u32)..=(160 + max_dx as u32) {
            // 跳过身体中心区域（围巾环绕脖子）
            let cx_dist = (px as f64 - 160.0).abs();
            let inner_r = 12.0;
            if cx_dist > inner_r - 2.0 && cx_dist < max_dx {
                let _ = s.set_pixel(px, row, scarf_red);
            }
        }
    }
    // 围巾左侧垂下（波浪形）
    draw_wave(&mut s, 136, 140, 108, 170, 10.0, 2.5, scarf_red);
    draw_wave(&mut s, 138, 140, 110, 170, 8.0, 2.3, scarf_light);
    draw_wave(&mut s, 134, 140, 106, 170, 12.0, 2.8, scarf_dark);
    // 填充左侧围巾宽度
    for t in (0..=40).step_by(1) {
        let tt = t as f64 / 40.0;
        let bx = 137.0 + (108.0 - 137.0) * tt + 10.0 * (tt * 2.5 * 2.0 * PI).sin();
        let by = 140.0 + (170.0 - 140.0) * tt - 6.0 * (tt * 2.5 * 2.0 * PI).cos();
        for w in 0..=6_u32 {
            let _ = s.set_pixel(bx.round() as u32 + w, by.round() as u32 + w / 2, scarf_red);
        }
    }
    // 围巾末端流苏
    draw_arc_points(&mut s, 108, 172, 8, PI * 0.6, PI * 1.2, scarf_dark);

    // 围巾右侧短飘
    draw_wave(&mut s, 160, 135, 200, 158, 8.0, 2.0, scarf_red);
    draw_wave(&mut s, 160, 135, 200, 158, 6.0, 1.8, scarf_light);

    // ── 阶段10: 头饰/帽子（弧形连帽斗篷帽） ──
    println!("[10] 绘制头饰...");
    // 后帽（先画，在脸部后面）
    s.draw_circle(160, 85, 32, hood_inner, true).unwrap();
    s.draw_circle(160, 85, 32, green_dark, false).unwrap();
    // 帽尖（向后垂）
    draw_arc_points(&mut s, 188, 80, 25, PI * (-0.6), PI * 0.2, green_cape);
    s.draw_circle(192, 52, 12, green_cape, true).unwrap();
    s.draw_circle(192, 52, 12, green_dark, false).unwrap();
    // 帽尖尾部小球
    s.draw_circle(196, 42, 6, green_light, true).unwrap();

    // 羽毛（插在帽子上，飘逸）
    let feather_base_x = 186u32;
    let feather_base_y = 42u32;
    // 羽轴（弯曲）
    for t in 0..=30_u32 {
        let tt = t as f64 / 30.0;
        let fx = feather_base_x as f64 + tt * 35.0 + 6.0 * (tt * PI * 2.5).sin();
        let fy = feather_base_y as f64 - tt * 40.0 + 8.0 * (tt * PI * 2.0).cos();
        let _ = s.set_pixel(fx.round() as u32, fy.round() as u32, feather_gray);
    }
    // 羽毛左侧细纹
    for t in 0..=25_u32 {
        let tt = t as f64 / 25.0;
        let fx = feather_base_x as f64 + tt * 30.0 + 8.0 * (tt * PI * 2.5).sin() - 3.0;
        let fy = feather_base_y as f64 - tt * 35.0 + 6.0 * (tt * PI * 2.0).cos();
        let _ = s.set_pixel(fx.round() as u32, fy.round() as u32, feather_white);
    }
    // 羽毛右侧细纹
    for t in 0..=25_u32 {
        let tt = t as f64 / 25.0;
        let fx = feather_base_x as f64 + tt * 32.0 + 5.0 * (tt * PI * 2.5).sin() + 2.0;
        let fy = feather_base_y as f64 - tt * 38.0 + 7.0 * (tt * PI * 2.0).cos();
        let _ = s.set_pixel(fx.round() as u32, fy.round() as u32, feather_white);
    }

    // ── 阶段11: 脸部（圆润柔和） ──
    println!("[11] 绘制脸部...");
    // 圆脸基础
    s.draw_circle(160, 95, 30, skin, true).unwrap();
    s.draw_circle(160, 95, 30, skin_shadow, false).unwrap();
    // 下巴微圆
    s.draw_circle(160, 118, 18, skin, true).unwrap();
    s.draw_circle(160, 118, 18, skin_shadow, false).unwrap();
    // 填充衔接
    for row in 95..=108_u32 {
        let r1 = ((30.0 * 30.0 - (row as f64 - 95.0).powi(2)).max(0.0)).sqrt();
        let r2 = ((18.0 * 18.0 - (row as f64 - 118.0).powi(2)).max(0.0)).sqrt();
        let max_w = r1.max(r2);
        for px in (160 - max_w as u32)..=(160 + max_w as u32) {
            let _ = s.set_pixel(px, row, skin);
        }
    }
    // 面部高光（额头、鼻梁、颧骨）
    s.draw_circle(160, 82, 16, skin_highlight, true).unwrap();
    s.draw_circle(160, 95, 14, skin, true).unwrap(); // 覆盖中间
    s.draw_circle(155, 98, 8, skin_highlight, true).unwrap();
    s.draw_circle(165, 98, 8, skin_highlight, true).unwrap();

    // 头发（刘海，柔和弧线）
    for row in 68..=78_u32 {
        let half_w = ((30.0_f64).powi(2) - (row as f64 - 95.0).powi(2)).max(0.0).sqrt();
        let _wave = ((row as f64 - 68.0) * 0.8).sin() * 4.0;
        for px in (160 - half_w as u32)..=(160 + half_w as u32) {
            let _ = s.set_pixel(px, row, hair_brown);
        }
    }
    // 刘海弧线轮廓（柔和的几缕）
    draw_arc_points(&mut s, 160, 82, 28, PI * 0.8, PI * 1.2, hair_dark);
    draw_arc_points(&mut s, 160, 80, 26, PI * 0.75, PI * 1.25, hair_brown);
    draw_arc_points(&mut s, 160, 78, 24, PI * 0.7, PI * 1.3, hair_light);
    // 右侧一绺稍长头发
    draw_arc_points(&mut s, 180, 88, 16, PI * 0.5, PI * 0.9, hair_brown);

    // 眉毛（柔和弧线）
    draw_arc_points(&mut s, 148, 92, 8, PI * 0.1, PI * 0.7, hair_dark);
    draw_arc_points(&mut s, 172, 92, 8, PI * 0.3, PI * 0.9, hair_dark);

    // 眼睛（椭圆，用两个叠加的圆模拟）
    // 左眼
    s.draw_circle(148, 98, 6, eye_white, true).unwrap();
    s.draw_circle(148, 98, 6, black, false).unwrap();
    s.draw_circle(149, 99, 3, eye_color, true).unwrap();
    s.set_pixel(149, 99, black).unwrap(); // 瞳孔
    s.set_pixel(148, 97, eye_white).unwrap(); // 高光点
    // 右眼
    s.draw_circle(172, 98, 6, eye_white, true).unwrap();
    s.draw_circle(172, 98, 6, black, false).unwrap();
    s.draw_circle(173, 99, 3, eye_color, true).unwrap();
    s.set_pixel(173, 99, black).unwrap();
    s.set_pixel(172, 97, eye_white).unwrap();

    // 鼻子（小弧线）
    draw_arc_points(&mut s, 160, 102, 5, PI * 0.85, PI * 1.15, skin_shadow);

    // 嘴巴（微笑弧线）
    draw_arc_points(&mut s, 160, 112, 8, PI * 0.1, PI * 0.9, Color::new(180, 120, 90, 255));

    // ── 阶段12: 护肩/肩甲 ──
    println!("[12] 绘制护肩...");
    // 左肩圆形护甲
    s.draw_circle(108, 148, 14, tunic_brown, true).unwrap();
    s.draw_circle(108, 148, 14, tunic_dark, false).unwrap();
    s.draw_circle(108, 148, 11, tunic_light, false).unwrap();
    // 铆钉点缀
    s.draw_circle(100, 140, 2, gold, true).unwrap();
    s.draw_circle(116, 140, 2, gold, true).unwrap();
    s.draw_circle(108, 138, 2, gold, true).unwrap();
    // 右肩圆形护甲
    s.draw_circle(212, 148, 14, tunic_brown, true).unwrap();
    s.draw_circle(212, 148, 14, tunic_dark, false).unwrap();
    s.draw_circle(212, 148, 11, tunic_light, false).unwrap();
    s.draw_circle(204, 140, 2, gold, true).unwrap();
    s.draw_circle(220, 140, 2, gold, true).unwrap();
    s.draw_circle(212, 138, 2, gold, true).unwrap();

    // ── 阶段13: 披风前襟飘带 ──
    println!("[13] 绘制披风飘带...");
    for t in 0..=40_u32 {
        let tt = t as f64 / 40.0;
        let bx = 185.0 + tt * 15.0 + 8.0 * (tt * PI * 3.0).sin();
        let by = 146.0 + tt * 50.0 + 5.0 * (tt * PI * 2.0).cos();
        for w in 0..=4_u32 {
            let _ = s.set_pixel(bx.round() as u32 + w, by.round() as u32 + w / 3, green_cape);
        }
    }
    // 飘带末端
    draw_arc_points(&mut s, 198, 198, 8, PI * 0.3, PI * 0.9, green_dark);

    // ── 阶段14: 细节装饰 ──
    println!("[14] 绘制装饰细节...");
    // 皮甲边缘金色铆钉装饰线
    let rivet_positions: &[(u32, u32)] = &[
        (140, 158), (152, 150), (168, 150), (180, 158),
        (136, 175), (184, 175), (145, 200), (175, 200),
    ];
    for &(rx, ry) in rivet_positions {
        s.draw_circle(rx, ry, 2, gold, true).unwrap();
    }
    // 左膝护垫
    s.draw_circle(138, 260, 9, tunic_brown, true).unwrap();
    s.draw_circle(138, 260, 9, tunic_dark, false).unwrap();
    s.draw_circle(138, 260, 3, gold, true).unwrap();
    // 右膝护垫
    s.draw_circle(182, 260, 9, tunic_brown, true).unwrap();
    s.draw_circle(182, 260, 9, tunic_dark, false).unwrap();
    s.draw_circle(182, 260, 3, gold, true).unwrap();

    // 披风肩部固定扣
    s.draw_circle(135, 138, 6, gold, true).unwrap();
    s.draw_circle(135, 138, 6, gold_dark, false).unwrap();
    s.draw_circle(185, 138, 6, gold, true).unwrap();
    s.draw_circle(185, 138, 6, gold_dark, false).unwrap();

    // 颈饰/项链
    draw_arc_points(&mut s, 160, 134, 16, PI * 0.1, PI * 0.9, gold);
    s.draw_circle(160, 148, 5, gold, true).unwrap();
    s.draw_circle(160, 148, 3, eye_color, true).unwrap(); // 绿宝石吊坠

    // ====================================================
    // 验证 & 保存
    // ====================================================
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  绘制完成！正在验证与保存...");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    verify_drawing(
        &s, green_cape, green_light, tunic_brown, tunic_dark, tunic_light,
        skin, skin_shadow, scarf_red, scarf_dark, pants_blue, pants_dark,
        boot_brown, boot_dark, hair_brown, hair_light, hair_dark, eye_color, black,
        gold, gold_dark, bag_brown, bag_dark, eye_white, feather_white,
        blade_gray,
    );

    let out_path = out_dir.join("adventurer.png");
    s.canvas.save_png(&out_path).unwrap();
    println!("\n  ✅ 已保存 → {}", out_path.display());

    // 统计
    let w = s.canvas.width();
    let h = s.canvas.height();
    let mut visible = 0usize;
    for y in 0..h {
        for x in 0..w {
            if let Ok(c) = s.canvas.get_pixel(x, y) {
                if c.a > 0 {
                    visible += 1;
                }
            }
        }
    }
    println!(
        "\n  画布 {}×{} | 图层数: {} | 可见像素: {}",
        w, h, s.layer_count(), visible
    );

    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║       冒险家绘制完成! 🗡️🛡️                          ║");
    println!("╚══════════════════════════════════════════════════════╝");
}

/// 验证关键像素位置颜色
#[allow(clippy::too_many_arguments)]
fn verify_drawing(
    s: &Session,
    green_cape: Color,
    _green_light: Color,
    _tunic_brown: Color,
    _tunic_dark: Color,
    tunic_light: Color,
    skin: Color,
    _skin_shadow: Color,
    _scarf_red: Color,
    _scarf_dark: Color,
    _pants_blue: Color,
    _pants_dark: Color,
    boot_brown: Color,
    _boot_dark: Color,
    hair_brown: Color,
    _hair_light: Color,
    _hair_dark: Color,
    _eye_color: Color,
    _black: Color,
    gold: Color,
    _gold_dark: Color,
    _bag_brown: Color,
    _bag_dark: Color,
    eye_white: Color,
    _feather_white: Color,
    _blade_gray: Color,
) {
    let mut ok = 0u32;
    let mut fail = 0u32;

    // 验证策略：
    // - 四角必须为透明
    // - 选定的无重叠位置必须匹配预期颜色
    // - 有重叠/渐变的区域使用 None（任意不透明即可）验证角色存在性
    let checks: &[(&str, u32, u32, Option<Color>)] = &[
        // ── 背景透明 ──
        ("背景透明(NW)",            2,   2,   Some(Color::TRANSPARENT)),
        ("背景透明(NE)",            310, 5,   Some(Color::TRANSPARENT)),
        ("背景透明(SW)",            5,   315, Some(Color::TRANSPARENT)),
        ("背景透明(SE)",            310, 315, Some(Color::TRANSPARENT)),
        // ── 颜色严格验证（无重叠区域） ──
        ("帽尖绿色",                192, 52,  Some(green_cape)),
        ("刘海棕",                  160, 72,  Some(hair_brown)),
        ("左眼白",                  145, 96,  Some(eye_white)),
        ("右眼白",                  169, 98,  Some(eye_white)),
        ("皮甲亮面",                160, 175, Some(tunic_light)),
        ("左拳皮肤",                112, 212, Some(skin)),
        ("右拳皮肤",                208, 212, Some(skin)),
        ("左肩铆钉",                108, 138, Some(gold)),
        ("右肩铆钉",                212, 138, Some(gold)),
        ("左靴圆头",                130, 312, Some(boot_brown)),
        ("右靴圆头",                190, 312, Some(boot_brown)),
        // ── 存在性验证（任意不透明即可） ──
        ("脸有肤色",                152, 105, None),
        ("右眼有瞳",                173, 99,  None),
        ("围巾有红色",              145, 135, None),
        ("披风有绿色",              120, 280, None),
        ("剑柄有金色",              110, 150, None),
        ("腰带扣有颜色",            160, 220, None),
        ("左裤有蓝色",              130, 268, None),
        ("右裤有蓝色",              190, 268, None),
        ("项链有宝石",              160, 148, None),
        ("帽尖球非透",              196, 42,  None),
        ("帽端有像素",              192, 50,  None),
        ("身体中心非透",            160, 180, None),
        ("膝盖有护垫",              138, 260, None),
        ("剑鞘末端非透",            110, 184, None),
        ("背包有像素",              145, 210, None),
    ];

    for (label, x, y, expected) in checks {
        match s.canvas.get_pixel(*x, *y) {
            Ok(actual) => {
                let pass = match expected {
                    Some(exp) => actual == *exp,
                    None => actual.a > 0, // 任意非透明即可
                };
                if pass {
                    ok += 1;
                } else {
                    println!(
                        "  ⚠  {} ({},{}) 期望 {:?} 实际 {:?}",
                        label, x, y, expected, actual
                    );
                    fail += 1;
                }
            }
            Err(e) => {
                println!("  ❌ {} ({},{}) 读取失败: {}", label, x, y, e);
                fail += 1;
            }
        }
    }

    println!("  验证: {}/{} 通过", ok, ok + fail);
}
