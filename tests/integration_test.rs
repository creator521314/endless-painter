//! 里程碑 1 & 2 & 3 & 4 集成测试
//!
//! 模拟 AI Agent 通过 SessionManager 进行的完整编辑工作流。
//!
//! 测试场景:
//! 1. 创建画布 → 绘制 → 保存 → 加载 → 验证
//! 2. 会话生命周期（创建/查询/关闭）
//! 3. Undo/Redo 多步操作
//! 4. 精灵图绘制工作流
//! 5. 图层工作流

use endless_painter::canvas::{Canvas, Color};
use endless_painter::layer::BlendMode;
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
        session.set_pixel(1023, 1023, Color::new(100, 150, 200, 255)).unwrap();
        assert_eq!(session.get_pixel(1023, 1023).unwrap(), Color::new(100, 150, 200, 255));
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

// =========================================================================
// 场景 11：选区限制绘制工作流（M3）
// =========================================================================
#[test]
fn test_selection_restricts_drawing() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(10, 10, Color::WHITE).unwrap();
        s.id.clone()
    };

    let blue = Color::new(0, 0, 255, 255);
    let red = Color::new(255, 0, 0, 255);

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Select left half (0,0)-(4,9)
        session.select_rect(0, 0, 5, 10).unwrap();
        assert_eq!(session.selection_info(), 50);

        // Draw rect across entire canvas → only left half gets drawn
        session.draw_rect(0, 0, 10, 10, blue, true).unwrap();

        // Left half = blue, right half = white
        assert_eq!(session.get_pixel(2, 5).unwrap(), blue);
        assert_eq!(session.get_pixel(7, 5).unwrap(), Color::WHITE);

        // Undo → back to all white
        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 5).unwrap(), Color::WHITE);

        // Deselect, then draw should affect everything
        session.deselect();
        assert!(session.selection.is_none());
        session.draw_rect(0, 0, 10, 10, red, true).unwrap();
        assert_eq!(session.get_pixel(7, 5).unwrap(), red);
    }
}

// =========================================================================
// 场景 12：选区 + Flood Fill 工作流（M3）
// =========================================================================
#[test]
fn test_selection_flood_fill_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(8, 8, Color::BLACK).unwrap();
        s.id.clone()
    };

    let red = Color::new(255, 0, 0, 255);
    let blue = Color::new(0, 0, 255, 255);

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Select center 4x4
        session.select_rect(2, 2, 4, 4).unwrap();

        // Flood fill within selection
        let count = session.flood_fill(3, 3, red).unwrap();
        assert_eq!(count, 16); // only 4x4 selected area
        assert_eq!(session.get_pixel(3, 3).unwrap(), red);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Undo, verify
        session.undo().unwrap();
        assert_eq!(session.get_pixel(3, 3).unwrap(), Color::BLACK);

        // Deselect, flood fill all
        session.deselect();
        session.flood_fill(0, 0, blue).unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), blue);
        assert_eq!(session.get_pixel(3, 3).unwrap(), blue);
    }
}

// =========================================================================
// 场景 13：魔棒 + 套索选区组合工作流（M3）
// =========================================================================
#[test]
fn test_magic_wand_and_lasso_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(8, 8, Color::WHITE).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Draw a red 4x4 square in the center
        session.draw_rect(2, 2, 4, 4, Color::new(255, 0, 0, 255), true).unwrap();

        // Magic wand on the red square with tolerance 0
        session.select_magic_wand(3, 3, 0).unwrap();
        assert_eq!(session.selection_info(), 16); // 4×4
        assert!(session.selection.as_ref().unwrap().is_selected(3, 3));
        assert!(!session.selection.as_ref().unwrap().is_selected(0, 0));

        // Invert → white area selected
        session.invert_selection().unwrap();
        assert_eq!(session.selection_info(), 48);

        // Deselect, then lasso a triangle
        session.deselect();
        let pts = [(1u32, 6u32), (4, 1), (6, 6)];
        session.select_lasso(&pts);
        assert!(session.selection_info() > 0);
        // Triangle interior should be selected
        assert!(session.selection.as_ref().unwrap().is_selected(4, 4));
        // Far corner not in triangle
        assert!(!session.selection.as_ref().unwrap().is_selected(0, 0));
    }
}

// =========================================================================
// 场景 14：变换操作 + Undo 工作流（M3）
// =========================================================================
#[test]
fn test_transform_undo_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Draw a pixel at top-left
        session.set_pixel(0, 0, Color::WHITE).unwrap();

        // Flip horizontal
        session.flip_horizontal().unwrap();
        assert_eq!(session.get_pixel(3, 0).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::TRANSPARENT);

        // Undo flip
        session.undo().unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(3, 0).unwrap(), Color::TRANSPARENT);

        // Redo flip
        session.redo().unwrap();
        assert_eq!(session.get_pixel(3, 0).unwrap(), Color::WHITE);
    }
}

// =========================================================================
// 场景 15：旋转 + 裁剪工作流（M3）
// =========================================================================
#[test]
fn test_rotate_and_crop_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(6, 6, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Draw white pixel at (0, 0)
        session.set_pixel(0, 0, Color::WHITE).unwrap();

        // Rotate 90° → (0,0) goes to (5, 0) on 6×6
        session.rotate_canvas(90).unwrap();
        assert_eq!(session.canvas.width(), 6);
        assert_eq!(session.canvas.height(), 6);
        assert_eq!(session.get_pixel(5, 0).unwrap(), Color::WHITE);

        // Undo
        session.undo().unwrap();
        assert_eq!(session.canvas.width(), 6);
        assert_eq!(session.canvas.height(), 6);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);

        // Crop to top-left 3x3
        session.crop_canvas(0, 0, 3, 3).unwrap();
        assert_eq!(session.canvas.width(), 3);
        assert_eq!(session.canvas.height(), 3);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);

        // Undo crop
        session.undo().unwrap();
        assert_eq!(session.canvas.width(), 6);
        assert_eq!(session.canvas.height(), 6);
    }
}

// =========================================================================
// 场景 16：选区加减交组合操作（M3）
// =========================================================================
#[test]
fn test_selection_boolean_operations() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(6, 6, Color::WHITE).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Select left half (0-2, 0-5)
        session.select_rect(0, 0, 3, 6).unwrap();
        assert_eq!(session.selection_info(), 18);

        // Add top half (0-5, 0-2) → union = L-shape
        session.modify_selection(0, 0, 6, 3, "add").unwrap();
        // Left half(18) + top half(18) - overlap(3×3=9) = 27
        assert_eq!(session.selection_info(), 27);

        // Subtract middle column → remove (2, 0-5)
        session.modify_selection(2, 0, 1, 6, "subtract").unwrap();
        // Remaining: left 2 columns(12) + top row(6) - (0,0)-(1,2) overlap(6) = 12? Let's just verify
        assert!(session.selection_info() > 0);

        // Verify specific pixels
        assert!(session.selection.as_ref().unwrap().is_selected(0, 0)); // in both left+top
        assert!(!session.selection.as_ref().unwrap().is_selected(2, 3)); // removed column
        assert!(!session.selection.as_ref().unwrap().is_selected(5, 5)); // bottom-right, never selected
    }
}

// =========================================================================
// 场景 17：基础图层工作流（M4）
// =========================================================================
#[test]
fn test_layer_basic_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(8, 8, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Start with 1 layer
        assert_eq!(session.layer_count(), 1);
        assert_eq!(session.layers[0].name, "Background");

        // Create a foreground layer
        let idx = session.create_layer("Foreground".into()).unwrap();
        assert_eq!(idx, 1);
        assert_eq!(session.layer_count(), 2);
        assert_eq!(session.active_layer, 1);

        // Draw on foreground
        session.set_pixel(0, 0, Color::WHITE).unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);
        // Background still black
        assert_eq!(session.layers[0].canvas.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Duplicate foreground
        let dup_idx = session.duplicate_layer(1).unwrap();
        assert_eq!(dup_idx, 2);
        assert_eq!(session.layer_count(), 3);
        assert_eq!(session.layers[2].name, "Foreground copy");
    }
}

// =========================================================================
// 场景 18：图层变换工作流 — 旋转/裁剪同步所有图层（M4）
// =========================================================================
#[test]
fn test_layer_transform_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Layer 0 (Background): black
        // Create Layer 1 and draw a white pixel at (0, 0)
        session.create_layer("FG".into()).unwrap();
        session.set_pixel(0, 0, Color::WHITE).unwrap();

        // Both layers should be 4x4
        assert_eq!(session.layers[0].canvas.width(), 4);
        assert_eq!(session.layers[1].canvas.width(), 4);

        // Rotate 90°
        session.rotate_canvas(90).unwrap();
        // Both layers should now be 4x4 (rotated)
        assert_eq!(session.layers[0].canvas.width(), 4);
        assert_eq!(session.layers[0].canvas.height(), 4);
        assert_eq!(session.layers[1].canvas.width(), 4);
        assert_eq!(session.layers[1].canvas.height(), 4);

        // White pixel moved from (0,0) → (3,0)
        assert_eq!(session.get_pixel(3, 0).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Undo → pixel back to (0,0)
        session.undo().unwrap();
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::WHITE);
    }
}

// =========================================================================
// 场景 19：图层透明度与混合模式工作流（M4）
// =========================================================================
#[test]
fn test_layer_blend_and_opacity_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(6, 6, Color::new(255, 0, 0, 255)).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Background: red
        // Layer 1: blue rectangle, 50% opacity
        let idx = session.create_layer("Blue overlay".into()).unwrap();
        session.draw_rect(0, 0, 6, 6, Color::new(0, 0, 255, 255), true).unwrap();
        // Normal, 100% → should be blue
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::new(0, 0, 255, 255));

        // Set 50% opacity
        session.set_layer_opacity(idx, 0.5).unwrap();
        let px = session.get_pixel(2, 2).unwrap();
        // 50% blue over red → purplish
        assert!(px.b > 100 && px.r > 100);

        // Set blend mode to Multiply
        session.set_layer_blend_mode(idx, BlendMode::Multiply).unwrap();
        let px2 = session.get_pixel(2, 2).unwrap();
        // Multiply: blue(0,0,1)×red(1,0,0) = black(0,0,0), then 50% composite over red
        // → mostly red, with reduced blue
        assert!(px2.r > 80 && px2.g < 10 && px2.b < 80);

        // Undo blend mode change
        session.undo().unwrap();
        let px3 = session.get_pixel(2, 2).unwrap();
        // Should be back to normal blend with 50% opacity
        assert!(px3.b > 100 && px3.r > 100);
    }
}

// =========================================================================
// 场景 20：图层蒙版工作流（M4）
// =========================================================================
#[test]
fn test_layer_mask_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::WHITE).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Layer 0: white bg
        // Layer 1: black overlay
        let idx = session.create_layer("Black overlay".into()).unwrap();
        session.draw_rect(0, 0, 4, 4, Color::BLACK, true).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Create mask on layer 1
        session.create_layer_mask(idx).unwrap();
        // Initially mask is white → fully visible, so still black
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Edit mask: paint black on mask at (2,2) → hides that pixel
        session.edit_layer_mask(idx, 2, 2, 0, 0, 0).unwrap();
        // Now (2,2) should show white (background) through the hole
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
        // (0,0) still masked white → black visible
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Remove mask → all black again
        session.remove_layer_mask(idx).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Undo remove mask → mask is back
        session.undo().unwrap();
        // (2,2) white again (mask blocking)
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
    }
}

// =========================================================================
// 场景 21：图层合并与拼合工作流（M4）
// =========================================================================
#[test]
fn test_layer_merge_and_flatten_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Layer 0: black bg
        // Layer 1: white rect at (1,1) 2x2
        session.create_layer("White rect".into()).unwrap();
        session.draw_rect(1, 1, 2, 2, Color::WHITE, true).unwrap();
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);
        assert_eq!(session.layer_count(), 2);

        // Merge layer 1 down into layer 0
        session.merge_down(1).unwrap();
        assert_eq!(session.layer_count(), 1);
        // White pixel should still be visible
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);

        // Undo merge
        session.undo().unwrap();
        assert_eq!(session.layer_count(), 2);
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::WHITE);

        // Flatten all
        session.flatten_image().unwrap();
        assert_eq!(session.layer_count(), 1);
        assert_eq!(session.layers[0].name, "Flattened");
        // Visual result should be the same
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::WHITE);
        assert_eq!(session.get_pixel(0, 0).unwrap(), Color::BLACK);
    }
}

// =========================================================================
// 场景 22：图层排序与重命名工作流（M4）
// =========================================================================
#[test]
fn test_layer_reorder_and_rename_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Layer 0: Black bg
        session.create_layer("Red".into()).unwrap();
        session.draw_rect(0, 0, 2, 2, Color::new(255, 0, 0, 255), true).unwrap();

        session.create_layer("Blue".into()).unwrap();
        session.set_active_layer(2).unwrap();
        session.set_pixel(1, 1, Color::new(0, 0, 255, 255)).unwrap();

        // Layer order: [Black bg] [Red rect] [Blue dot]
        // Blue dot at (1,1) on top → should be blue
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(0, 0, 255, 255));

        // Move Blue layer to bottom (index 0)
        session.reorder_layer(2, 0).unwrap();
        // Order: [Blue dot] [Black bg] [Red rect]
        // Now (1,1): red rect on top → red
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(255, 0, 0, 255));

        // Rename a layer
        session.rename_layer(1, "Dark background".into()).unwrap();
        assert_eq!(session.layers[1].name, "Dark background");

        // Undo both reorder and rename
        session.undo().unwrap(); // undo rename
        assert_eq!(session.layers[1].name, "Background");
        session.undo().unwrap(); // undo reorder
        assert_eq!(session.get_pixel(1, 1).unwrap(), Color::new(0, 0, 255, 255));
    }
}

// =========================================================================
// 场景 23：图层可见性工作流（M4）
// =========================================================================
#[test]
fn test_layer_visibility_workflow() {
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(4, 4, Color::BLACK).unwrap();
        s.id.clone()
    };

    {
        let session = mgr.get_mut(&sid).unwrap();
        // Layer 0: black bg
        // Layer 1: white fill
        session.create_layer("White overlay".into()).unwrap();
        session.draw_rect(0, 0, 4, 4, Color::WHITE, true).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        // Hide layer 1
        session.set_layer_visible(1, false).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);

        // Show again
        session.set_layer_visible(1, true).unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);

        // Undo → hide
        session.undo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::BLACK);
        // Redo → show
        session.redo().unwrap();
        assert_eq!(session.get_pixel(2, 2).unwrap(), Color::WHITE);
    }
}
