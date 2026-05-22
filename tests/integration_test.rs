//! 里程碑 1 & 2 集成测试
//!
//! 模拟 AI Agent 通过 SessionManager 进行的完整编辑工作流。
//!
//! 测试场景:
//! 1. 创建画布 → 绘制 → 保存 → 加载 → 验证
//! 2. 会话生命周期（创建/查询/关闭）
//! 3. Undo/Redo 多步操作
//! 4. 精灵图绘制工作流

use endless_painter::canvas::{Canvas, Color};
use endless_painter::palette::Palette;
use endless_painter::session::SessionManager;

// =========================================================================
// 场景 1：创建画布 → 绘制像素 → 保存 PNG → 加载 PNG → 验证
// =========================================================================
#[test]
fn test_create_draw_save_load_verify() {
    let mut mgr = SessionManager::new();

    // 1. 创建 32x32 白色画布
    let sid = {
        let session = mgr.create(32, 32, Color::WHITE).unwrap();
        session.id.clone()
    };

    // 2. 绘制一个红色十字
    {
        let session = mgr.get_mut(&sid).unwrap();
        for i in 0..32 {
            session.set_pixel(i, 15, Color::new(255, 0, 0, 255)).unwrap(); // 水平线
            session.set_pixel(15, i, Color::new(255, 0, 0, 255)).unwrap(); // 垂直线
        }
        assert!(session.is_dirty());

        // 3. 保存为 PNG
        let path = std::env::temp_dir().join("endless_painter_m1_test_cross.png");
        session.canvas.save_png(&path).unwrap();
        session.mark_saved();
        assert!(!session.is_dirty());

        // 4. 加载并验证
        let session2 = mgr.create_from_canvas(Canvas::from_png(&path).unwrap());
        let sid2 = session2.id.clone();

        // 5. 验证加载后的像素
        let session2 = mgr.get(&sid2).unwrap();
        assert_eq!(session2.canvas.width(), 32);
        assert_eq!(session2.canvas.height(), 32);
        assert_eq!(session2.get_pixel(15, 15).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session2.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(session2.get_pixel(20, 15).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session2.get_pixel(15, 20).unwrap(), Color::new(255, 0, 0, 255));

        // 清理
        std::fs::remove_file(&path).ok();
    }
}

// =========================================================================
// 场景 2：会话生命周期
// =========================================================================
#[test]
fn test_session_lifecycle() {
    let mut mgr = SessionManager::new();

    // 创建多个会话
    let s1_id = {
        let s = mgr.create(8, 8, Color::BLACK).unwrap();
        s.id.clone()
    };
    let s2_id = {
        let s = mgr.create(16, 16, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };
    let s3_id = {
        let s = mgr.create(4, 4, Color::WHITE).unwrap();
        s.id.clone()
    };

    assert_eq!(mgr.count(), 3);
    assert!(mgr.exists(&s1_id));
    assert!(mgr.exists(&s2_id));
    assert!(mgr.exists(&s3_id));

    // 对 s1 进行编辑
    {
        let s1 = mgr.get_mut(&s1_id).unwrap();
        s1.set_pixel(0, 0, Color::new(255, 0, 0, 255)).unwrap();
        assert!(s1.is_dirty());
    }

    // 关闭 s2
    let removed = mgr.remove(&s2_id);
    assert!(removed.is_some());
    assert!(!mgr.exists(&s2_id));
    assert_eq!(mgr.count(), 2);

    // 关闭 s1（有未保存修改）
    let removed = mgr.remove(&s1_id);
    assert!(removed.unwrap().is_dirty());

    // 关闭 s3
    mgr.remove(&s3_id);
    assert_eq!(mgr.count(), 0);

    // 尝试获取不存在的会话
    assert!(mgr.get("nonexistent").is_none());
    assert!(mgr.get_mut("nonexistent").is_none());
}

// =========================================================================
// 场景 3：多步 Undo/Redo
// =========================================================================
#[test]
fn test_multi_step_undo_redo() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::BLACK).unwrap();
        s.id.clone()
    };

    // 绘制一个 2x2 方块: RED GREEN
    //                        YELLOW BLUE
    {
        let session = mgr.get_mut(&sid).unwrap();

        session.set_pixel(0, 0, Color::new(255, 0, 0, 255)).unwrap();   // red
        session.set_pixel(1, 0, Color::new(0, 255, 0, 255)).unwrap();   // green
        session.set_pixel(1, 1, Color::new(0, 0, 255, 255)).unwrap();   // blue
        session.set_pixel(0, 1, Color::new(255, 255, 0, 255)).unwrap(); // yellow

        // 验证最终状态
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session.get_pixel(1, 0).unwrap(), Color::new(0, 255, 0, 255));
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(0, 0, 255, 255));
        assert_eq!(session.get_pixel(0, 1).unwrap(), Color::new(255, 255, 0, 255));

        let history = session.history.history_info();
        assert_eq!(history.undo_count, 4); // 4 operations
        assert_eq!(history.redo_count, 0);
    }

    // Undo 全部 4 步
    {
        let session = mgr.get_mut(&sid).unwrap();
        for _ in 0..4 {
            session.undo().unwrap();
        }

        // 应该回到初始全黑状态
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert_eq!(session.get_pixel(1, 0).unwrap(), Color::BLACK);
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::BLACK);
        assert_eq!(session.get_pixel(0, 1).unwrap(), Color::BLACK);

        // 不能再 undo
        assert!(session.undo().is_err());

        let history = session.history.history_info();
        assert_eq!(history.undo_count, 0);
        assert_eq!(history.redo_count, 4);
    }

    // Redo 3 步: pos 0→1→2→3, canvas=E3 (red + green + blue)
    // E3 = state after first 3 ops: RED, GREEN, BLUE
    {
        let session = mgr.get_mut(&sid).unwrap();
        for _ in 0..3 {
            session.redo().unwrap();
        }

        // E3 = RED at (0,0) + GREEN at (1,0) + BLUE at (1,1)
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
        assert_eq!(session.get_pixel(1, 0).unwrap(), Color::new(0, 255, 0, 255));
        // blue has been redone, yellow not yet
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(0, 0, 255, 255));
        assert_eq!(session.get_pixel(0, 1).unwrap(), Color::BLACK);
    }
}

// =========================================================================
// 场景 4：像素精灵图绘制（模拟 AI 绘制一个简单笑脸图标）
// =========================================================================
#[test]
fn test_sprite_drawing_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(8, 8, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };

    let yellow = Color::new(255, 255, 0, 255);
    let black = Color::BLACK;

    // 绘制笑脸
    {
        let session = mgr.get_mut(&sid).unwrap();

        // 黄色圆形脸部
        let face_pixels: &[(u32, u32)] = &[
            (2,1),(3,1),(4,1),(5,1),
            (1,2),(2,2),(3,2),(4,2),(5,2),(6,2),
            (1,3),(2,3),(3,3),(4,3),(5,3),(6,3),
            (1,4),(2,4),(3,4),(4,4),(5,4),(6,4),
            (1,5),(2,5),(3,5),(4,5),(5,5),(6,5),
            (2,6),(3,6),(4,6),(5,6),
        ];
        for &(x, y) in face_pixels {
            session.set_pixel(x, y, yellow).unwrap();
        }

        // 眼睛 (黑色)
        session.set_pixel(2, 2, black).unwrap();
        session.set_pixel(5, 2, black).unwrap();

        // 嘴巴 (黑色)
        for x in 2..=5 {
            session.set_pixel(x, 5, black).unwrap();
        }
    }

    // 保存并验证
    let path = std::env::temp_dir().join("endless_painter_m1_test_smiley.png");
    {
        let session = mgr.get(&sid).unwrap();
        session.canvas.save_png(&path).unwrap();
    }

    let loaded = Canvas::from_png(&path).unwrap();
    assert_eq!(loaded.width(), 8);
    assert_eq!(loaded.height(), 8);
    assert_eq!(loaded.get_pixel(2, 2).unwrap(), Color::BLACK);
    assert_eq!(loaded.get_pixel(5, 2).unwrap(), Color::BLACK);
    assert_eq!(loaded.get_pixel(3, 0).unwrap(), Color::TRANSPARENT);
    assert_eq!(loaded.get_pixel(3, 3).unwrap(), Color::new(255, 255, 0, 255));

    // 清理
    std::fs::remove_file(&path).ok();
}

// =========================================================================
// 场景 5：1x1 画布边界测试
// =========================================================================
#[test]
fn test_1x1_canvas_undo_redo() {
    use endless_painter::session::Session;

    let mut session = Session::new("test-1x1".into(), 1, 1, Color::WHITE).unwrap();
    session.set_pixel(0, 0, Color::BLACK).unwrap();
    assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);
    assert!(session.set_pixel(1, 0, Color::WHITE).is_err()); // 越界

    session.undo().unwrap();
    assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);
    session.redo().unwrap();
    assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);
}

// =========================================================================
// 场景 6：大画布和无效尺寸
// =========================================================================
#[test]
fn test_large_canvas_and_invalid() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(1024, 1024, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        session.set_pixel(1023, 1023, Color::new(1, 2, 3, 4)).unwrap();
        assert_eq!(session.get_pixel(1023, 1023).unwrap(), Color::new(1, 2, 3, 4));
    }

    assert!(mgr.create(0, 10, Color::WHITE).is_err());
    assert!(mgr.create(10, 0, Color::WHITE).is_err());
}

// =========================================================================
// 场景 7：Flood Fill 工作流（M2）
// =========================================================================
#[test]
fn test_flood_fill_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(6, 6, Color::BLACK).unwrap();
        s.id.clone()
    };

    let red = Color::new(255, 0, 0, 255);
    let blue = Color::new(0, 0, 255, 255);

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Fill entire canvas red
        let count = session.flood_fill(0, 0, red).unwrap();
        assert_eq!(count, 36);
        assert_eq!(session.get_pixel(3, 3).unwrap(), red);
        assert!(session.history.can_undo());
    }

    // Undo → back to black, then new fill with blue
    {
        let session = mgr.get_mut(&sid).unwrap();
        session.undo().unwrap();
        assert_eq!(session.get_pixel(3, 3).unwrap(), Color::BLACK);
        session.flood_fill(0, 0, blue).unwrap();
        assert_eq!(session.get_pixel(3, 3).unwrap(), blue);
    }
}

// =========================================================================
// 场景 8：几何形状绘制工作流（M2）
// =========================================================================
#[test]
fn test_geometry_drawing_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(20, 20, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };

    let black = Color::BLACK;
    let red = Color::new(255, 0, 0, 255);

    {
        let session = mgr.get_mut(&sid).unwrap();

        // Filled rect background
        session.draw_rect(0, 0, 20, 20, black, true).unwrap();
        // Red stroke rect border
        session.draw_rect(2, 2, 16, 16, red, false).unwrap();
        // Line (not crossing the circle center we'll use)
        session.draw_line(0, 0, 19, 19, red).unwrap();
        // Filled circle at a position NOT on the diagonal line
        // Diagonal from (0,0)→(19,19) goes through (x,x) — so (5,15) is off-line
        session.draw_circle(5, 15, 2, red, true).unwrap();

        assert_eq!(session.get_pixel(0, 0).unwrap(), red); // line + rect corner
        assert_eq!(session.get_pixel(5, 15).unwrap(), red); // circle center
        assert_eq!(session.get_pixel(0, 19).unwrap(), black); // bg only
    }

    // Undo circle, verify center back to black
    {
        let session = mgr.get_mut(&sid).unwrap();
        session.undo().unwrap(); // undo circle
        assert_eq!(session.get_pixel(5, 15).unwrap(), black); // circle undone
    }
}

// =========================================================================
// 场景 9：调色板管理工作流（M2）
// =========================================================================
#[test]
fn test_palette_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();

        // Start with empty palette
        assert_eq!(session.palette.len(), 0);

        // Add colors
        let idx0 = session.palette.add_color(Color::new(255, 0, 0, 255));
        let idx1 = session.palette.add_color(Color::new(0, 255, 0, 255));
        assert_eq!(idx0, 0);
        assert_eq!(idx1, 1);
        assert_eq!(session.palette.len(), 2);

        // Set pixel by palette index
        session.set_pixel_by_index(0, 0, 0).unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));

        session.set_pixel_by_index(1, 1, 1).unwrap();
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(0, 255, 0, 255));

        // Modify palette color → canvas unaffected for already-drawn pixels
        session.palette.set_color(0, Color::new(0, 0, 255, 255));
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));

        // Remove color
        assert!(session.palette.remove_color(0));
        assert_eq!(session.palette.len(), 1);
    }
}

// =========================================================================
// 场景 10：混合绘制 + Undo/Redo 压力测试（M2）
// =========================================================================
#[test]
fn test_mixed_ops_undo_redo() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(10, 10, Color::WHITE).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Mix of different operations
        session.set_pixel(0, 0, Color::BLACK).unwrap();               // op 1
        session.draw_line(1, 1, 5, 1, Color::BLACK).unwrap();         // op 2
        session.draw_rect(2, 3, 3, 3, Color::BLACK, false).unwrap();  // op 3
        session.draw_circle(7, 7, 2, Color::BLACK, true).unwrap();    // op 4
        session.flood_fill(0, 9, Color::BLACK).unwrap();              // op 5

        let info = session.history.history_info();
        assert_eq!(info.undo_count, 5);
    }

    // Undo 3, then redo 2
    {
        let session = mgr.get_mut(&sid).unwrap();
        for _ in 0..3 {
            session.undo().unwrap();
        }
        let info = session.history.history_info();
        assert_eq!(info.undo_count, 2);
        assert_eq!(info.redo_count, 3);

        for _ in 0..2 {
            session.redo().unwrap();
        }
        let info = session.history.history_info();
        assert_eq!(info.undo_count, 4);
    }
}
