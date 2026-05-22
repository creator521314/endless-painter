//! 里程碑 1 全功能演示
//!
//! 运行方式：
//!   cargo run --example demo
//!
//! 演示流程：
//!   1. 创建画布
//!   2. 逐像素绘制精灵图（人物头像）
//!   3. 查看 ASCII 绘制结果
//!   4. 使用 Undo/Redo
//!   5. 保存 PNG
//!   6. 重新加载并验证
//!   7. 会话生命周期
//!   8. 边界条件测试

use endless_painter::canvas::{Canvas, Color};
use endless_painter::session::{Session, SessionManager};

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║        Endless Painter — 里程碑 1 功能演示           ║");
    println!("╚══════════════════════════════════════════════════════╝");
    println!();

    // ================================================================
    // 1. 创建画布
    // ================================================================
    println!("━━━ 1. 创建画布 ━━━");
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(16, 16, Color::TRANSPARENT).unwrap();
        println!("  ✅ 创建 16×16 透明画布");
        println!("  🆔 session_id: {}", s.id);
        s.id.clone()
    };

    // ================================================================
    // 2. 逐像素绘制精灵图
    // ================================================================
    println!();
    println!("━━━ 2. 绘制精灵图 ━━━");

    {
        let session = mgr.get_mut(&sid).unwrap();

        let skin  = Color::new(255, 204, 153, 255); // 肤色
        let eye   = Color::new(60, 30, 0, 255);     // 眼睛
        let mouth = Color::new(255, 80, 80, 255);   // 嘴巴
        let hair  = Color::new(80, 40, 20, 255);    // 头发
        let cheek = Color::new(255, 180, 170, 150); // 红晕

        let mut pixels_drawn = 0u32;

        // 脸部
        #[rustfmt::skip]
        let face = &[
                    (6,2),(7,2),(8,2),(9,2),
              (4,3),(5,3),(6,3),(7,3),(8,3),(9,3),(10,3),(11,3),
            (3,4),(4,4),(5,4),(6,4),(7,4),(8,4),(9,4),(10,4),(11,4),(12,4),
            (3,5),(4,5),(5,5),(6,5),(7,5),(8,5),(9,5),(10,5),(11,5),(12,5),
            (3,6),(4,6),(5,6),(6,6),(7,6),(8,6),(9,6),(10,6),(11,6),(12,6),
            (3,7),(4,7),(5,7),(6,7),(7,7),(8,7),(9,7),(10,7),(11,7),(12,7),
            (3,8),(4,8),(5,8),(6,8),(7,8),(8,8),(9,8),(10,8),(11,8),(12,8),
            (3,9),(4,9),(5,9),(6,9),(7,9),(8,9),(9,9),(10,9),(11,9),(12,9),
              (4,10),(5,10),(6,10),(7,10),(8,10),(9,10),(10,10),(11,10),
                (5,11),(6,11),(7,11),(8,11),(9,11),(10,11),
        ];
        for &(x, y) in face {
            session.set_pixel(x, y, skin).unwrap();
            pixels_drawn += 1;
        }

        // 头发
        #[rustfmt::skip]
        let hair_pixels = &[
            (5,2),(6,2),(7,2),(8,2),
            (4,3),(5,3),
            (3,4),
            (2,4),(3,5),
        ];
        for &(x, y) in hair_pixels {
            session.set_pixel(x, y, hair).unwrap();
            pixels_drawn += 1;
        }

        // 五官
        session.set_pixel(5, 5, eye).unwrap();
        session.set_pixel(7, 5, eye).unwrap();
        session.set_pixel(5, 8, mouth).unwrap();
        session.set_pixel(6, 9, mouth).unwrap();
        session.set_pixel(7, 8, mouth).unwrap();
        session.set_pixel(4, 7, cheek).unwrap();
        session.set_pixel(8, 7, cheek).unwrap();
        pixels_drawn += 7;

        let info = session.history.history_info();
        println!("  ✅ 绘制 {} 个像素", pixels_drawn);
        println!("  📜 历史条目: {} | 可撤销: {} | 可重做: {}",
            info.total_entries, info.undo_count, info.redo_count);
    }

    // ================================================================
    // 3. 查看绘制结果
    // ================================================================
    println!();
    println!("━━━ 3. ASCII 绘制结果 ━━━");
    {
        let session = mgr.get(&sid).unwrap();
        print_canvas_ascii(session);
    }

    // ================================================================
    // 4. Undo / Redo 演示
    // ================================================================
    println!();
    println!("━━━ 4. Undo / Redo ━━━");

    {
        let session = mgr.get_mut(&sid).unwrap();
        let info = session.history.history_info();
        println!("  📜 初始 | 总计: {} | 可撤销: {} | 可重做: {}",
            info.total_entries, info.undo_count, info.redo_count);

        for i in 1..=5 {
            session.undo().unwrap();
            let info = session.history.history_info();
            println!("     ↩ undo #{i} → 可撤销: {} / 可重做: {}", info.undo_count, info.redo_count);
        }
        println!("  撤销 5 步后的画面:");
        print_canvas_ascii(session);

        for i in 1..=3 {
            session.redo().unwrap();
            let info = session.history.history_info();
            println!("     ↪ redo #{i} → 可撤销: {} / 可重做: {}", info.undo_count, info.redo_count);
        }
        println!("  重做 3 步后的画面:");
        print_canvas_ascii(session);

        println!("  ✅ Undo/Redo 工作正常");
    }

    // ================================================================
    // 5. 保存 PNG 文件
    // ================================================================
    println!();
    println!("━━━ 5. 保存 PNG ━━━");

    let output_dir = std::env::current_dir()
        .unwrap()
        .join("examples")
        .join("output");
    let _ = std::fs::create_dir_all(&output_dir);

    let png_path = output_dir.join("demo_sprite.png");
    {
        let session = mgr.get_mut(&sid).unwrap();
        session.canvas.save_png(&png_path).unwrap();
        session.mark_saved();
        println!("  ✅ 已保存: {}", png_path.display());
        println!("  📏 {}×{} | dirty: {}", session.canvas.width(), session.canvas.height(), session.is_dirty());
    }

    // ================================================================
    // 6. 加载并验证 PNG
    // ================================================================
    println!();
    println!("━━━ 6. 加载并验证 PNG ━━━");

    {
        let loaded = Canvas::from_png(&png_path).unwrap();
        println!("  ✅ 加载成功: {}×{}", loaded.width(), loaded.height());

        let loaded_sid = {
            let s = mgr.create_from_canvas(loaded);
            println!("  🆔 新会话: {}", s.id);
            s.id.clone()
        };

        let session = mgr.get(&loaded_sid).unwrap();
        assert_eq!(session.get_pixel(6, 5).unwrap(), Color::new(255, 204, 153, 255));
        assert_eq!(session.get_pixel(5, 5).unwrap(), Color::new(60, 30, 0, 255));
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);
        println!("  ✅ 像素验证通过（肤色/眼睛/透明背景）");
    }

    // ================================================================
    // 7. 会话生命周期演示
    // ================================================================
    println!();
    println!("━━━ 7. 会话生命周期 ━━━");

    let s1_id = {
        let s = mgr.create(8, 8, Color::BLACK).unwrap();
        s.id.clone()
    };
    let s2_id = {
        let s = mgr.create(4, 4, Color::WHITE).unwrap();
        s.id.clone()
    };

    println!("  📊 活跃会话: {}", mgr.count());
    println!("  s1 存在: {} | s2 存在: {}", mgr.exists(&s1_id), mgr.exists(&s2_id));

    // 编辑 → dirty
    {
        let s = mgr.get_mut(&s1_id).unwrap();
        s.set_pixel(0, 0, Color::new(255, 0, 0, 255)).unwrap();
        println!("  ✏️  s1 dirty: {}", s.is_dirty());
    }

    // 关闭
    mgr.remove(&s2_id);
    println!("  ❌ 关闭 s2 → 剩余: {}", mgr.count());
    mgr.remove(&s1_id);
    println!("  ❌ 关闭 s1 → 剩余: {}", mgr.count());

    // ================================================================
    // 8. 边界条件测试
    // ================================================================
    println!();
    println!("━━━ 8. 边界条件 ━━━");

    // 1x1 画布 undo/redo
    {
        let mut s = Session::new("1x1".into(), 1, 1, Color::WHITE).unwrap();
        s.set_pixel(0, 0, Color::BLACK).unwrap();
        assert!(s.set_pixel(1, 0, Color::WHITE).is_err());
        println!("  ✅ 1×1 越界保护");

        s.undo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);
        s.redo().unwrap();
        assert_eq!(s.get_pixel(0, 0).unwrap(), Color::BLACK);
        println!("  ✅ 1×1 Undo/Redo");
    }

    // 零尺寸拒绝
    assert!(Canvas::new(0, 10, Color::WHITE).is_err());
    assert!(Canvas::new(10, 0, Color::WHITE).is_err());
    println!("  ✅ 零尺寸拒绝");

    // ================================================================
    // 9. 历史信息
    // ================================================================
    println!();
    println!("━━━ 9. 操作历史 ━━━");

    {
        let session = mgr.get(&sid).unwrap();
        let info = session.history.history_info();
        println!("  总条目: {} | 可撤销: {} | 可重做: {}", info.total_entries, info.undo_count, info.redo_count);
        println!("  最近操作:");
        for (i, desc) in info.undo_descriptions.iter().rev().take(5).enumerate() {
            println!("    {}. {}", i + 1, desc);
        }
    }

    // ================================================================
    // 总结
    // ================================================================
    println!();
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║            演示完成 — 所有功能正常 ✅                 ║");
    println!("╠══════════════════════════════════════════════════════╣");
    println!("║  ✅ Canvas 创建 / 像素读写                            ║");
    println!("║  ✅ PNG 保存与加载                                    ║");
    println!("║  ✅ 多步 Undo / Redo                                  ║");
    println!("║  ✅ 操作历史查询                                       ║");
    println!("║  ✅ 会话生命周期管理                                   ║");
    println!("║  ✅ 边界保护                                          ║");
    println!("╠══════════════════════════════════════════════════════╣");
    println!("║  生成文件: examples/output/demo_sprite.png            ║");
    println!("╚══════════════════════════════════════════════════════╝");
}

// =========================================================================
// ASCII 画布打印
// =========================================================================

fn print_canvas_ascii(session: &Session) {
    let w = session.canvas.width();
    let h = session.canvas.height();
    println!("  ┌{}┐", "──".repeat(w as usize));
    for y in 0..h {
        print!("  │");
        for x in 0..w {
            let c = session.get_pixel(x, y).unwrap();
            let ch = match (c.r, c.g, c.b, c.a) {
                (0, 0, 0, 0) | (0, 0, 0, 255) => '·',
                (255, 255, 255, _) => ' ',           // 白色背景
                (255, 204, 153, _) => '█',            // 肤色
                (60, 30, 0, _) => '@',                // 眼睛
                (255, 80, 80, _) => 'O',              // 嘴巴
                (80, 40, 20, _) => '^',               // 头发
                (255, 180, 170, _) => 'o',            // 红晕
                _ => {
                    if c.a == 0 { '·' } else { '?' }
                }
            };
            print!("{} ", ch);
        }
        println!("│");
    }
    println!("  └{}┘", "──".repeat(w as usize));
    println!("  █=肤色  @=眼睛  O=嘴巴  ^=头发  o=红晕  ·=透明");
}
