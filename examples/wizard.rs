//! 紫袍法师 — 320×320 像素艺术
//!
//! 角色特征：RGB 男性角色、巫师帽、法杖、紫色衣袍、透明背景
//! 使用 Session（图层）绘制各部件后合成。
//!
//! 运行方式：cargo run --example wizard --release
//!
//! 输出文件：examples/output/wizard.png

use endless_painter::canvas::Color;
use endless_painter::session::Session;

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║    Endless Painter — 紫袍法师 320×320 绘制          ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    let out_dir = std::env::current_dir()
        .unwrap()
        .join("examples/output");
    let _ = std::fs::create_dir_all(&out_dir);

    // ── 调色板 ──────────────────────────────────────────
    // 紫色系（衣服/帽子）
    let purple      = Color::new(120, 40, 180, 255);
    let purple_dark = Color::new(80, 20, 130, 255);
    let purple_lt   = Color::new(170, 100, 230, 255);
    // 金色（装饰/帽子带/腰带）
    let gold        = Color::new(220, 180, 50, 255);
    let gold_lt     = Color::new(250, 220, 100, 255);
    // 肤色
    let skin        = Color::new(255, 200, 150, 255);
    let skin_bright = Color::new(255, 225, 185, 255);
    // 眼睛
    let eye_white   = Color::WHITE;
    let eye_blue    = Color::new(60, 140, 220, 255);
    let black       = Color::BLACK;
    // 胡须
    let beard_gray  = Color::new(180, 170, 160, 255);
    let beard_lt    = Color::new(220, 215, 205, 255);
    // 法杖
    let staff_wood  = Color::new(140, 90, 40, 255);
    let staff_dark  = Color::new(90, 50, 20, 255);
    // 宝石/魔法效果
    let gem_blue    = Color::new(80, 200, 255, 255);
    let gem_lt      = Color::new(180, 240, 255, 255);
    let gem_white   = Color::new(230, 250, 255, 255);
    // 靴子
    let boot        = Color::new(50, 25, 15, 255);
    // 腰带
    let belt_brown  = Color::new(100, 55, 30, 255);
    let buckle      = Color::new(230, 190, 80, 255);

    // ── 创建会话（透明背景）─────────────────────────────
    let mut s = Session::new(
        "wizard".into(),
        320,
        320,
        Color::TRANSPARENT,
    )
    .unwrap();
    println!("画布: 320×320（透明背景）");

    // ========================================================
    // 绘制角色（直接在 Background 图层上）
    // ========================================================

    // ── 0. 法杖（先画，在身体后面） ──
    println!("\n[0] 绘制法杖...");
    // 法杖主体（长杆）
    s.draw_rect(240, 55, 10, 240, staff_wood, true).unwrap();
    // 法杖阴影/高光
    s.draw_rect(240, 55, 3, 240, staff_dark, true).unwrap();
    s.draw_rect(248, 55, 2, 240, gold, true).unwrap();

    // 法杖顶部圆头
    s.draw_circle(245, 55, 8, gold, true).unwrap();
    s.draw_circle(245, 55, 8, gold_lt, false).unwrap();
    // 宝石镶座
    s.draw_circle(245, 55, 5, gold_lt, true).unwrap();
    // 宝石
    s.draw_circle(245, 55, 4, gem_blue, true).unwrap();
    s.draw_circle(245, 55, 4, gem_lt, false).unwrap();
    // 宝石高光
    s.set_pixel(243, 53, gem_white).unwrap();
    s.set_pixel(244, 54, gem_white).unwrap();

    // 法杖底部
    s.draw_rect(241, 290, 8, 8, staff_dark, true).unwrap();
    s.draw_circle(245, 298, 5, staff_dark, true).unwrap();

    // ── 1. 巫师帽（顶部尖帽） ──
    println!("[1] 绘制巫师帽...");

    // 帽身（三角形区域用逐行矩形模拟）
    // 尖帽从 y=10 到 y=58，宽度从 4 到 100
    for row in 0..48_u32 {
        let hat_y = 10 + row;
        // 宽度在底部最宽，顶部最窄
        let half_w = (row as f64 * 1.05) as u32 + 2;
        let hat_x = 160 - half_w;
        let hat_w = half_w * 2;
        // 交替使用紫色和深紫色产生条纹
        let stripe = if row % 6 < 3 { purple } else { purple_dark };
        s.draw_rect(hat_x, hat_y, hat_w, 1, stripe, true).unwrap();
    }

    // 帽顶装饰球
    s.draw_circle(160, 8, 4, gold, true).unwrap();
    s.draw_circle(160, 8, 4, gold_lt, false).unwrap();

    // 帽檐（宽大的圆边）
    s.draw_rect(104, 56, 112, 8, purple_dark, true).unwrap();
    s.draw_rect(104, 56, 112, 8, purple, false).unwrap();
    // 帽檐底边金色装饰线
    s.draw_rect(104, 62, 112, 2, gold, true).unwrap();

    // 帽身金色环带
    s.draw_rect(112, 40, 96, 4, gold, true).unwrap();
    s.draw_rect(112, 40, 96, 4, gold_lt, false).unwrap();

    // ── 2. 头部/脸部 ──
    println!("[2] 绘制脸部...");
    let _face_cx: u32 = 160;
    let _face_cy: u32 = 90;

    // 脸型（略方，偏男性）
    s.draw_rect(130, 66, 60, 52, skin, true).unwrap();
    // 下巴（圆角效果）
    s.draw_rect(136, 118, 48, 4, skin, true).unwrap();
    // 额头
    s.draw_rect(136, 64, 48, 4, skin_bright, true).unwrap();
    // 脸颊两侧略微收窄
    s.draw_rect(130, 100, 8, 18, skin, true).unwrap();
    s.draw_rect(182, 100, 8, 18, skin, true).unwrap();

    // 眉毛（粗浓，男性特征）
    s.draw_rect(138, 78, 18, 3, beard_gray, true).unwrap();
    s.draw_rect(164, 78, 18, 3, beard_gray, true).unwrap();

    // 眼睛
    // 左眼
    s.draw_rect(138, 82, 16, 8, eye_white, true).unwrap();
    s.draw_rect(138, 82, 16, 8, black, false).unwrap();
    s.draw_circle(146, 86, 2, eye_blue, true).unwrap();
    s.set_pixel(146, 86, black).unwrap(); // 瞳孔中心高光
    // 右眼
    s.draw_rect(166, 82, 16, 8, eye_white, true).unwrap();
    s.draw_rect(166, 82, 16, 8, black, false).unwrap();
    s.draw_circle(174, 86, 2, eye_blue, true).unwrap();
    s.set_pixel(174, 86, black).unwrap(); // 瞳孔中心高光

    // 鼻子（简洁竖线）
    s.draw_rect(158, 90, 4, 8, Color::new(220, 170, 120, 255), true)
        .unwrap();

    // 嘴（小弧线，在胡须上方）
    s.draw_rect(150, 104, 20, 3, Color::new(180, 110, 80, 255), true).unwrap();
    s.draw_rect(152, 106, 16, 2, Color::new(200, 130, 100, 255), true).unwrap();

    // 胡须（浓密，男性特征）
    // 下颌胡子
    for row in 0..12_u32 {
        let by = 110 + row;
        let bw = 30 + row * 3;
        s.draw_rect(160 - bw / 2, by, bw, 1, beard_gray, true).unwrap();
    }
    // 下颌胡子高光
    for row in 0..8_u32 {
        let by = 112 + row;
        let bw = 20 + row * 2;
        s.draw_rect(160 - bw / 2, by, bw, 1, beard_lt, true).unwrap();
    }
    // 鬓角胡子
    s.draw_rect(130, 100, 6, 20, beard_gray, true).unwrap();
    s.draw_rect(184, 100, 6, 20, beard_gray, true).unwrap();

    // ── 3. 脖子 ──
    println!("[3] 绘制脖子...");
    s.draw_rect(148, 122, 24, 10, skin, true).unwrap();
    // 衣领（紫色V领）
    s.draw_rect(144, 130, 6, 12, purple_dark, true).unwrap();
    s.draw_rect(170, 130, 6, 12, purple_dark, true).unwrap();
    // V领金色镶边
    s.draw_rect(142, 128, 4, 4, gold, true).unwrap();
    s.draw_rect(174, 128, 4, 4, gold, true).unwrap();
    s.draw_rect(150, 130, 20, 2, gold, true).unwrap();

    // ── 4. 身体/长袍 ──
    println!("[4] 绘制长袍...");

    // 上身（宽肩逐步收窄）
    s.draw_rect(124, 136, 72, 30, purple, true).unwrap();
    s.draw_rect(120, 166, 80, 30, purple, true).unwrap();
    s.draw_rect(114, 196, 92, 60, purple, true).unwrap();
    // 长袍下半部（展开的裙摆）
    s.draw_rect(104, 256, 112, 36, purple, true).unwrap();
    s.draw_rect(96, 280, 128, 16, purple, true).unwrap();

    // 长袍深色阴影（左侧暗面）
    s.draw_rect(120, 166, 12, 100, purple_dark, true).unwrap();
    s.draw_rect(104, 256, 14, 40, purple_dark, true).unwrap();

    // 长袍高光（右侧亮面）
    s.draw_rect(188, 196, 6, 80, purple_lt, true).unwrap();
    s.draw_rect(194, 256, 6, 36, purple_lt, true).unwrap();

    // 长袍边缘金色镶边
    s.draw_rect(134, 136, 2, 10, gold, true).unwrap();
    s.draw_rect(184, 136, 2, 10, gold, true).unwrap();
    // V领垂直线
    s.draw_rect(158, 132, 4, 30, gold, true).unwrap();

    // 长袍前襟金色装饰线
    s.draw_rect(158, 160, 4, 80, gold, true).unwrap();
    // 横向装饰条
    for &ly in &[180, 200, 220, 240] {
        s.draw_rect(148, ly, 24, 2, gold_lt, true).unwrap();
    }

    // 长袍底部金色镶边
    s.draw_rect(98, 292, 124, 3, gold, true).unwrap();

    // ── 5. 腰带 ──
    println!("[5] 绘制腰带...");
    s.draw_rect(116, 252, 88, 8, belt_brown, true).unwrap();
    s.draw_rect(116, 252, 88, 8, gold, false).unwrap();
    // 腰带扣
    s.draw_rect(152, 250, 16, 12, buckle, true).unwrap();
    s.draw_rect(152, 250, 16, 12, gold, false).unwrap();
    // 扣中心宝石
    s.draw_rect(158, 253, 4, 6, gem_blue, true).unwrap();

    // ── 6. 左臂（拿法杖的手，需要覆盖到法杖上方） ──
    println!("[6] 绘制手臂...");

    // 右上臂（自然下垂或微抬）
    s.draw_rect(196, 150, 18, 60, purple, true).unwrap();
    s.draw_rect(196, 150, 6, 60, purple_dark, true).unwrap();
    // 右前臂
    s.draw_rect(200, 210, 14, 40, purple, true).unwrap();
    // 右手（自然垂下）
    s.draw_rect(202, 250, 14, 12, skin, true).unwrap();
    // 手指
    s.draw_rect(202, 250, 3, 10, skin_bright, true).unwrap();
    s.draw_rect(208, 250, 3, 10, skin_bright, true).unwrap();
    s.draw_rect(213, 250, 3, 8, skin_bright, true).unwrap();

    // 右臂金色护腕
    s.draw_rect(198, 244, 18, 4, gold, true).unwrap();

    // 左臂（抬起拿法杖）
    // 上臂
    s.draw_rect(118, 150, 18, 50, purple, true).unwrap();
    s.draw_rect(128, 150, 8, 50, purple_lt, true).unwrap();
    // 前臂（伸向法杖）
    s.draw_rect(130, 190, 14, 40, purple, true).unwrap();
    s.draw_rect(144, 200, 40, 12, purple, true).unwrap();
    // 左手抓法杖处
    s.draw_rect(236, 200, 12, 14, skin, true).unwrap();
    s.draw_rect(236, 200, 12, 14, skin_bright, false).unwrap();
    // 手指环绕法杖
    s.draw_rect(234, 200, 4, 14, skin, true).unwrap();
    s.draw_rect(246, 200, 4, 14, skin, true).unwrap();

    // 左臂金色护腕
    s.draw_rect(132, 188, 12, 4, gold, true).unwrap();

    // ── 7. 腿部/鞋子 ──
    println!("[7] 绘制腿部和靴子...");

    // 双腿（从袍底露出）
    s.draw_rect(128, 296, 26, 12, purple_dark, true).unwrap();
    s.draw_rect(166, 296, 26, 12, purple_dark, true).unwrap();

    // 靴子
    // 左靴
    s.draw_rect(122, 304, 36, 14, boot, true).unwrap();
    s.draw_rect(122, 304, 36, 14, buckle, false).unwrap();
    // 右靴
    s.draw_rect(162, 304, 36, 14, boot, true).unwrap();
    s.draw_rect(162, 304, 36, 14, buckle, false).unwrap();

    // 靴子金色装饰
    s.draw_rect(122, 302, 36, 2, gold, true).unwrap();
    s.draw_rect(162, 302, 36, 2, gold, true).unwrap();

    // ── 8. 魔法粒子特效 ──
    println!("[8] 绘制魔法粒子特效...");

    // 法杖顶端魔法光环（多层同心圆）
    s.draw_circle(245, 42, 10, gem_lt, false).unwrap();
    s.draw_circle(245, 42, 8, gem_blue, false).unwrap();
    s.draw_circle(245, 42, 6, gem_lt, false).unwrap();

    // 散射魔法粒子（小方块/点）
    let particles: &[(u32, u32, Color)] = &[
        (232, 36, gem_lt),
        (258, 38, gem_blue),
        (240, 30, gem_white),
        (250, 28, gem_lt),
        (225, 44, gem_blue),
        (262, 48, gem_white),
        (238, 48, gem_lt),
        (228, 34, gem_blue),
        (255, 24, gem_white),
        (260, 32, gem_lt),
        (220, 40, gem_blue),
        (234, 24, gem_white),
    ];
    for &(px, py, color) in particles {
        let _ = s.set_pixel(px, py, color);
    }

    // 左手法杖处小光晕
    s.set_pixel(234, 195, gem_lt).unwrap();
    s.set_pixel(250, 192, gem_blue).unwrap();
    s.set_pixel(233, 212, gem_lt).unwrap();
    s.set_pixel(252, 210, gem_white).unwrap();

    // 指尖魔法光点
    // 右手边有小火花
    for &(px, py) in &[(218, 248), (222, 244), (226, 250), (220, 254)] {
        let _ = s.set_pixel(px, py, gem_lt);
    }

    // ========================================================
    // 验证 & 输出
    // ========================================================
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  绘制完成！正在保存...");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    verify_drawing(
        &s, purple, purple_dark, gold, gold_lt, skin, eye_white,
        eye_blue, black, beard_gray, staff_wood, gem_blue,
        gem_lt, boot,
    );

    let out_path = out_dir.join("wizard.png");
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
    println!("║       紫袍法师绘制完成! 🧙‍♂️✨                      ║");
    println!("╚══════════════════════════════════════════════════════╝");
}

/// 验证关键像素位置颜色
fn verify_drawing(
    s: &Session,
    purple: Color,
    purple_dark: Color,
    gold: Color,
    gold_lt: Color,
    skin: Color,
    eye_white: Color,
    eye_blue: Color,
    black: Color,
    beard_gray: Color,
    staff_wood: Color,
    gem_blue: Color,
    gem_lt: Color,
    boot: Color,
) {
    let mut ok = 0u32;
    let mut fail = 0u32;

    let checks: &[(&str, u32, u32, Color)] = &[
        // 背景透明
        ("背景透明(左上)",          2,   2,   Color::TRANSPARENT),
        ("背景透明(右上)",          310, 5,   Color::TRANSPARENT),
        // 帽子
        ("帽顶金球",                160, 6,   gold),
        ("帽身紫色",                160, 24,  purple),
        ("帽身深紫条纹",            160, 32,  purple_dark),
        ("帽身金色环带",            160, 41,  gold),
        ("帽檐紫色",                160, 58,  purple_dark),
        // 脸部
        ("脸部肤色",                160, 80,  skin),
        ("左眼白",                  142, 85,  eye_white),
        ("右眼蓝瞳",                175, 86,  eye_blue),
        ("左瞳孔黑",                146, 86,  black),
        // 胡须
        ("下颌胡须",                160, 120, beard_gray),
        // 衣领
        ("V领金镶边",              160, 130, gold),
        // 长袍
        ("长袍紫色",                144, 175, purple),
        ("长袍暗面(左)",            126, 200, purple_dark),
        ("长袍前襟装饰线",          160, 240, gold_lt),
        // 腰带
        ("腰带扣边框",              152, 251, gold),
        ("腰带扣宝石",              160, 254, gem_blue),
        // 手臂
        ("右臂紫色",                208, 180, purple),
        ("左手肤色(抓法杖)",        240, 206, skin),
        // 法杖
        ("法杖木杆",                245, 120, staff_wood),
        ("法杖顶金球",              245, 62,  gold),
        ("法杖宝石蓝",              245, 55,  gem_blue),
        // 魔法粒子
        ("魔法光环",                255, 42,  gem_lt),
        ("散射粒子",                232, 36,  gem_lt),
        // 靴子
        ("左靴",                    140, 308, boot),
        ("右靴金边",                180, 302, gold),
    ];

    for (label, x, y, expected) in checks {
        match s.canvas.get_pixel(*x, *y) {
            Ok(actual) if actual == *expected => {
                ok += 1;
            }
            Ok(actual) => {
                println!(
                    "  ⚠ {} ({},{}) 期望 {:?} 实际 {:?}",
                    label, x, y, expected, actual
                );
                fail += 1;
            }
            Err(e) => {
                println!("  ❌ {} ({},{}) 读取失败: {}", label, x, y, e);
                fail += 1;
            }
        }
    }

    println!("  验证: {}/{} 通过", ok, ok + fail);
}
