//! Iron Man Full Body — 1024×1024 像素艺术
//!
//! 使用几何绘制原语 + 调色板绘制钢铁侠全身肖像（含手、脚）。
//! 运行方式：cargo run --example ironman
//!
//! 输出文件：examples/output/ironman.png

use endless_painter::canvas::{Canvas, Color};
use endless_painter::palette::Palette;

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║    Endless Painter — Iron Man 1024×1024 绘制         ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    // ── 调色板 ──────────────────────────────────────────────
    let mut pal = Palette::new("Iron Man");
    let red       = Color::new(210, 35, 35, 255);
    let dark_red  = Color::new(155, 25, 25, 255);
    let gold      = Color::new(215, 175, 55, 255);
    let lt_gold   = Color::new(245, 210, 95, 255);
    let eye_glow  = Color::new(190, 235, 255, 255);
    let arc_blue  = Color::new(80, 195, 255, 255);
    let arc_white = Color::new(220, 245, 255, 255);
    let dark      = Color::new(40, 35, 40, 255);
    let outline   = Color::BLACK;

    pal.add_color(red);
    pal.add_color(dark_red);
    pal.add_color(gold);
    pal.add_color(lt_gold);
    pal.add_color(eye_glow);
    pal.add_color(arc_blue);
    pal.add_color(arc_white);
    pal.add_color(dark);
    pal.add_color(outline);
    println!("调色板: {} 种颜色", pal.len());

    // ── 画布（透明背景）────────────────────────────────────
    let w: u32 = 1024;
    let h: u32 = 1024;
    let mut c = Canvas::new(w, h, Color::TRANSPARENT).unwrap();
    println!("画布: {w}×{h}, 共 {} 像素（透明背景）", c.pixel_count());

    // ========================================================
    // 1. 头盔
    // ========================================================
    println!("\n[1/9] 绘制头盔...");
    let head_cx: u32 = 512;
    let head_cy: u32 = 200;

    // 头盔红色主体 — 圆形 + 顶部补平
    c.draw_circle(head_cx, head_cy, 190, red, true).unwrap();
    c.draw_rect(322, 30, 380, 150, red, true).unwrap();

    // 头盔顶部金色装饰条
    c.draw_rect(322, 28, 380, 6, lt_gold, true).unwrap();

    // 面部金色面板
    c.draw_rect(422, 160, 180, 240, gold, true).unwrap();
    c.draw_rect(422, 160, 180, 240, lt_gold, false).unwrap();

    // 额头顶部装饰线
    c.draw_rect(412, 164, 200, 6, lt_gold, true).unwrap();

    // 头盔中线（额头→鼻梁）
    c.draw_rect(508, 168, 8, 100, gold, true).unwrap();

    // 面颊红色区域（金色面板两侧）
    c.draw_rect(360, 320, 62, 70, red, true).unwrap();
    c.draw_rect(602, 320, 62, 70, red, true).unwrap();

    // 下颌金色
    c.draw_rect(442, 370, 140, 30, gold, true).unwrap();
    c.draw_rect(442, 370, 140, 30, lt_gold, false).unwrap();

    // 颈部
    c.draw_rect(472, 390, 80, 36, dark_red, true).unwrap();
    // 脖子横纹
    for i in 0..3 {
        let ny = 395 + i * 10;
        c.draw_rect(475, ny, 74, 2, gold, true).unwrap();
    }

    // ========================================================
    // 2. 眼睛
    // ========================================================
    println!("[2/9] 绘制眼睛...");
    let ley: u32 = 210;
    let lew: u32 = 62;
    let leh: u32 = 28;

    // 左眼
    c.draw_rect(440, ley, lew, leh, eye_glow, true).unwrap();
    c.draw_rect(440, ley, lew, leh, arc_white, false).unwrap();
    // 右眼
    c.draw_rect(522, ley, lew, leh, eye_glow, true).unwrap();
    c.draw_rect(522, ley, lew, leh, arc_white, false).unwrap();

    // 鼻梁金色装饰
    c.draw_rect(480, 242, 64, 4, lt_gold, true).unwrap();

    // ========================================================
    // 3. 嘴部
    // ========================================================
    println!("[3/9] 绘制嘴部...");

    // 嘴部凹槽
    c.draw_rect(482, 335, 60, 22, dark, true).unwrap();
    c.draw_rect(482, 335, 60, 22, outline, false).unwrap();
    // 嘴部上方金色线
    c.draw_rect(490, 329, 44, 4, gold, true).unwrap();

    // ========================================================
    // 4. 胸部装甲 + 肩部
    // ========================================================
    println!("[4/9] 绘制胸甲与肩甲...");

    // 胸甲主体
    c.draw_rect(340, 426, 344, 210, red, true).unwrap();
    c.draw_rect(340, 426, 344, 210, gold, false).unwrap();

    // 肩甲
    c.draw_rect(260, 426, 80, 180, dark_red, true).unwrap();
    c.draw_rect(260, 426, 80, 180, red, false).unwrap();
    c.draw_rect(684, 426, 80, 180, dark_red, true).unwrap();
    c.draw_rect(684, 426, 80, 180, red, false).unwrap();

    // 胸甲中心竖线
    c.draw_rect(508, 426, 8, 210, gold, true).unwrap();

    // 胸甲水平装饰线
    c.draw_rect(350, 536, 324, 4, gold, true).unwrap();
    c.draw_rect(350, 606, 324, 4, gold, true).unwrap();

    // ========================================================
    // 5. 弧形反应堆
    // ========================================================
    println!("[5/9] 绘制反应堆...");
    let arc_cx: u32 = 512;
    let arc_cy: u32 = 510;

    c.draw_circle(arc_cx, arc_cy, 38, gold, true).unwrap();
    c.draw_circle(arc_cx, arc_cy, 38, lt_gold, false).unwrap();
    c.draw_circle(arc_cx, arc_cy, 30, arc_blue, true).unwrap();
    c.draw_circle(arc_cx, arc_cy, 22, arc_white, true).unwrap();
    c.draw_circle(arc_cx, arc_cy, 14, arc_blue, true).unwrap();
    c.draw_circle(arc_cx, arc_cy, 14, eye_glow, false).unwrap();
    c.draw_circle(arc_cx, arc_cy, 7, arc_white, true).unwrap();

    // 反应堆上下三角装饰
    for i in 0..16_u32 {
        let ww = i * 3;
        if ww > 0 {
            let _ = c.draw_rect(arc_cx - ww / 2, arc_cy - 38 - 16 + i, ww, 1, lt_gold, true);
            let _ = c.draw_rect(arc_cx - ww / 2, arc_cy + 38 + i, ww, 1, lt_gold, true);
        }
    }

    // ========================================================
    // 6. 手臂
    // ========================================================
    println!("[6/9] 绘制手臂...");

    // 左上臂
    c.draw_rect(194, 462, 56, 150, red, true).unwrap();
    c.draw_rect(194, 462, 56, 150, gold, false).unwrap();
    // 右上臂
    c.draw_rect(774, 462, 56, 150, red, true).unwrap();
    c.draw_rect(774, 462, 56, 150, gold, false).unwrap();

    // 肘部金色关节
    c.draw_rect(199, 602, 46, 14, gold, true).unwrap();
    c.draw_rect(779, 602, 46, 14, gold, true).unwrap();

    // 左前臂
    c.draw_rect(199, 616, 46, 146, red, true).unwrap();
    c.draw_rect(199, 616, 46, 146, dark_red, false).unwrap();
    // 右前臂
    c.draw_rect(779, 616, 46, 146, red, true).unwrap();
    c.draw_rect(779, 616, 46, 146, dark_red, false).unwrap();

    // ========================================================
    // 7. 手部（掌部 + 掌心炮）
    // ========================================================
    println!("[7/9] 绘制手部...");
    let hy_palm: u32 = 762;

    // 左掌
    c.draw_rect(184, hy_palm, 61, 46, gold, true).unwrap();
    c.draw_rect(184, hy_palm, 61, 46, lt_gold, false).unwrap();
    // 右掌
    c.draw_rect(779, hy_palm, 61, 46, gold, true).unwrap();
    c.draw_rect(779, hy_palm, 61, 46, lt_gold, false).unwrap();

    // 手指（简化矩形）
    for fi in 0..4_u32 {
        let lfx = 185 + fi * 15;
        let rfx = 780 + fi * 15;
        c.draw_rect(lfx, hy_palm - 12, 10, 14, gold, true).unwrap();
        c.draw_rect(rfx, hy_palm - 12, 10, 14, gold, true).unwrap();
    }

    // 掌心炮
    let rep_cy: u32 = hy_palm + 23;
    // 左掌心炮
    c.draw_circle(214, rep_cy, 14, arc_blue, true).unwrap();
    c.draw_circle(214, rep_cy, 14, arc_white, false).unwrap();
    c.draw_circle(214, rep_cy, 7, arc_white, true).unwrap();
    // 右掌心炮
    c.draw_circle(810, rep_cy, 14, arc_blue, true).unwrap();
    c.draw_circle(810, rep_cy, 14, arc_white, false).unwrap();
    c.draw_circle(810, rep_cy, 7, arc_white, true).unwrap();

    // ========================================================
    // 8. 腰部 + 腿
    // ========================================================
    println!("[8/9] 绘制腰部与腿部...");

    // 腰部护甲
    c.draw_rect(350, 636, 324, 56, red, true).unwrap();
    c.draw_rect(350, 636, 324, 56, gold, false).unwrap();

    // 金色腰带
    c.draw_rect(360, 682, 304, 10, gold, true).unwrap();

    // 左大腿
    c.draw_rect(394, 700, 68, 112, red, true).unwrap();
    c.draw_rect(394, 700, 68, 112, gold, false).unwrap();
    // 右大腿
    c.draw_rect(562, 700, 68, 112, red, true).unwrap();
    c.draw_rect(562, 700, 68, 112, gold, false).unwrap();

    // 膝盖金色护甲
    c.draw_rect(394, 812, 68, 26, gold, true).unwrap();
    c.draw_rect(562, 812, 68, 26, gold, true).unwrap();

    // 左小腿
    c.draw_rect(394, 838, 68, 100, red, true).unwrap();
    c.draw_rect(394, 838, 68, 100, dark_red, false).unwrap();
    // 右小腿
    c.draw_rect(562, 838, 68, 100, red, true).unwrap();
    c.draw_rect(562, 838, 68, 100, dark_red, false).unwrap();

    // 小腿装饰线
    for i in 0..3_u32 {
        let ly = 852 + i * 30;
        c.draw_rect(398, ly, 60, 2, gold, true).unwrap();
        c.draw_rect(566, ly, 60, 2, gold, true).unwrap();
    }

    // ========================================================
    // 9. 脚部（战靴）+ 底部文字
    // ========================================================
    println!("[9/9] 绘制战靴...");

    // 左靴
    c.draw_rect(378, 938, 100, 48, dark_red, true).unwrap();
    c.draw_rect(378, 938, 100, 48, red, false).unwrap();
    c.draw_rect(378, 938, 100, 4, lt_gold, true).unwrap();
    // 右靴
    c.draw_rect(546, 938, 100, 48, dark_red, true).unwrap();
    c.draw_rect(546, 938, 100, 48, red, false).unwrap();
    c.draw_rect(546, 938, 100, 4, lt_gold, true).unwrap();

    // 底部文字线 — STARK INDUSTRIES 风格
    c.draw_rect(360, 1002, 304, 4, arc_blue, true).unwrap();
    c.draw_rect(400, 1010, 224, 2, arc_blue, true).unwrap();

    // ========================================================
    // 四角粒子（极简）
    // ========================================================
    for &(px, py) in &[(60, 60), (964, 60), (60, 964), (964, 964)] {
        let _ = c.set_pixel(px, py, arc_white);
    }

    // ========================================================
    // 验证 & 输出
    // ========================================================
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  绘制完成！正在保存...");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    verify_drawing(&c, red, gold, eye_glow, arc_blue, arc_white, dark_red);

    let out_dir = std::env::current_dir().unwrap().join("examples/output");
    let _ = std::fs::create_dir_all(&out_dir);
    let out_path = out_dir.join("ironman.png");
    c.save_png(&out_path).unwrap();
    println!("\n  ✅ 已保存 → {}", out_path.display());

    // 统计
    let mut visible_px = 0usize;
    let mut unique_colors: std::collections::HashSet<(u8, u8, u8)> =
        std::collections::HashSet::new();
    for y in 0..h {
        for x in 0..w {
            let col = c.get_pixel(x, y).unwrap();
            if col.a > 0 {
                visible_px += 1;
                unique_colors.insert((col.r, col.g, col.b));
            }
        }
    }
    println!("  画布 {w}×{h} = {} 像素", c.pixel_count());
    println!("  可见像素: {visible_px} ({} 唯一颜色)", unique_colors.len());

    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║       Iron Man 绘制完成! 🦾                          ║");
    println!("╚══════════════════════════════════════════════════════╝");
}

/// 快速验证关键像素位置
fn verify_drawing(
    c: &Canvas,
    red: Color,
    gold: Color,
    eye_glow: Color,
    arc_blue: Color,
    arc_white: Color,
    dark_red: Color,
) {
    let mut ok = 0u32;
    let mut fail = 0u32;

    let checks: &[(&str, u32, u32, Color)] = &[
        ("背景透明",          10,  10,  Color::TRANSPARENT),
        ("头盔顶部红",        512, 100, red),
        ("面部金色面板",      512, 240, gold),
        ("左眼发光",          460, 224, eye_glow),
        ("右眼发光",          540, 224, eye_glow),
        ("反应堆蓝色环",      486, 510, arc_blue),
        ("反应堆白色芯",      512, 510, arc_white),
        ("胸甲红色",          400, 500, red),
        ("胸甲中心金线",      512, 620, gold),
        ("左掌心炮蓝环",      203, 785, arc_blue),
        ("右掌心炮蓝环",      799, 785, arc_blue),
        ("左大腿红",          428, 750, red),
        ("右大腿红",          596, 750, red),
        ("左膝盖金",          428, 825, gold),
        ("左小腿红",          428, 880, red),
        ("左靴暗红",          400, 960, dark_red),
        ("右靴暗红",          580, 960, dark_red),
    ];

    for (label, x, y, expected) in checks {
        match c.get_pixel(*x, *y) {
            Ok(actual) if actual == *expected => {
                ok += 1;
            }
            Ok(actual) => {
                println!("  ⚠ {} ({},{}) 期望 {:?} 实际 {:?}", label, x, y, expected, actual);
                fail += 1;
            }
            Err(e) => {
                println!("  ❌ {} ({},{}) 读取失败: {}", label, x, y, e);
                fail += 1;
            }
        }
    }

    println!("  验证: {}/{} 通过", ok, ok + fail);
    if fail > 0 {
        println!("  ⚠  {} 项未通过（可能被后续绘制覆盖）", fail);
    }
}
