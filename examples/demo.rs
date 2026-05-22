//! 里程碑 1+2 全功能演示
//!
//! 运行方式：
//!   cargo run --example demo
//!
//! M1: Canvas / Pixel / PNG / Session / Undo-Redo
//! M2: Flood Fill / Line / Rect / Circle / Palette

use endless_painter::canvas::{Canvas, Color};
use endless_painter::palette::Palette;
use endless_painter::session::{Session, SessionManager};

fn main() {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║    Endless Painter — 里程碑 1+2 功能演示             ║");
    println!("╚══════════════════════════════════════════════════════╝\n");

    demo_m1_basics();
    demo_m2_flood_fill();
    demo_m2_geometry();
    demo_m2_palette();
    demo_m2_mixed_undo();

    println!("\n╔══════════════════════════════════════════════════════╗");
    println!("║          演示完成 — M1+M2 所有功能正常 ✅            ║");
    println!("╚══════════════════════════════════════════════════════╝");
}

// ---- M1: core basics (condensed) ----

fn demo_m1_basics() {
    println!("━━━ M1: 核心基础 ━━━");
    let mut mgr = SessionManager::new();
    let sid = {
        let s = mgr.create(16, 16, Color::TRANSPARENT).unwrap();
        s.id.clone()
    };
    let skin  = Color::new(255, 204, 153, 255);
    let eye   = Color::new(60, 30, 0, 255);
    let hair  = Color::new(80, 40, 20, 255);

    {
        let s = mgr.get_mut(&sid).unwrap();
        // Simple face
        #[rustfmt::skip]
        let face: &[(u32,u32)] = &[
            (6,3),(7,3),(8,3),(9,3),
            (4,4),(5,4),(6,4),(7,4),(8,4),(9,4),(10,4),(11,4),
            (3,5),(4,5),(5,5),(6,5),(7,5),(8,5),(9,5),(10,5),(11,5),(12,5),
            (3,6),(4,6),(5,6),(6,6),(7,6),(8,6),(9,6),(10,6),(11,6),(12,6),
            (3,7),(4,7),(5,7),(6,7),(7,7),(8,7),(9,7),(10,7),(11,7),(12,7),
            (3,8),(4,8),(5,8),(6,8),(7,8),(8,8),(9,8),(10,8),(11,8),(12,8),
            (4,9),(5,9),(6,9),(7,9),(8,9),(9,9),(10,9),(11,9),
        ];
        for &(x, y) in face { s.set_pixel(x, y, skin).unwrap(); }

        #[rustfmt::skip]
        let hair_px: &[(u32,u32)] = &[(5,3),(6,3),(7,3),(4,4),(5,4),(3,5)];
        for &(x, y) in hair_px { s.set_pixel(x, y, hair).unwrap(); }

        s.set_pixel(5, 5, eye).unwrap();
        s.set_pixel(7, 5, eye).unwrap();
    }

    let s = mgr.get(&sid).unwrap();
    println!("  ✅ canvas {w}x{h} | history entries: {n} | dirty: {d}",
        w=s.canvas.width(), h=s.canvas.height(),
        n=s.history.history_info().total_entries, d=s.is_dirty());
    print_canvas_ascii(s);

    // Save
    let out = std::env::current_dir().unwrap().join("examples/output");
    let _ = std::fs::create_dir_all(&out);
    mgr.get(&sid).unwrap().canvas.save_png(&out.join("m2_face.png")).unwrap();
    mgr.get_mut(&sid).unwrap().mark_saved();
    println!("  💾 saved → examples/output/m2_face.png\n");
}

// ---- M2: flood fill ----

fn demo_m2_flood_fill() {
    println!("━━━ M2: Flood Fill ━━━");
    let mut s = Session::new("ff-demo".into(), 6, 6, Color::TRANSPARENT).unwrap();
    let black = Color::BLACK;

    // Draw a border box
    s.draw_rect(0, 0, 6, 6, black, false).unwrap();
    println!("  [1] Draw border only");

    // Flood fill interior
    let count = s.flood_fill(3, 3, Color::new(255, 255, 0, 255)).unwrap();
    assert_eq!(count, 16);
    println!("  [2] Flood fill center → {count} px yellow");
    print_canvas_ascii(&s);

    // Undo fill → back to hollow
    s.undo().unwrap();
    assert_eq!(s.get_pixel(3, 3).unwrap(), Color::TRANSPARENT);
    println!("  [3] Undo → interior transparent again ✅\n");
}

// ---- M2: geometry ----

fn demo_m2_geometry() {
    println!("━━━ M2: 几何图形 ━━━");
    let mut s = Session::new("geo-demo".into(), 12, 12, Color::TRANSPARENT).unwrap();
    let red   = Color::new(255, 0, 0, 255);
    let green = Color::new(0, 255, 0, 255);
    let blue  = Color::new(0, 0, 255, 255);

    s.draw_rect(0, 0, 12, 12, blue, true).unwrap();
    s.draw_line(0, 0, 11, 11, red).unwrap();
    s.draw_rect(2, 3, 3, 3, green, false).unwrap();
    s.draw_circle(8, 3, 2, red, true).unwrap();

    assert_eq!(s.get_pixel(0, 0).unwrap(), red);   // line
    assert_eq!(s.get_pixel(0, 11).unwrap(), blue);  // bg
    assert_eq!(s.get_pixel(8, 3).unwrap(), red);   // circle center
    assert_eq!(s.get_pixel(2, 4).unwrap(), green); // rect left edge

    println!("  ✅ rect(fill) + line + rect(stroke) + circle(fill)");
    print_canvas_ascii(&s);

    // Undo circle
    s.undo().unwrap();
    assert_eq!(s.get_pixel(8, 3).unwrap(), blue);
    println!("  ↩ undo circle → center back to blue ✅\n");
}

// ---- M2: palette ----

fn demo_m2_palette() {
    println!("━━━ M2: 调色板 ━━━");
    let mut s = Session::new("pal-demo".into(), 4, 4, Color::BLACK).unwrap();

    // Load default 16-color palette
    s.palette = Palette::default_pixel_art();
    println!("  [1] Load default palette — {} colors", s.palette.len());

    // Add custom color
    let custom = Color::new(128, 0, 255, 255);
    let idx = s.palette.add_color(custom);
    println!("  [2] Add color #{idx}: rgba({},{},{},{}) → {} total",
        custom.r, custom.g, custom.b, custom.a, s.palette.len());

    // Set by palette index
    s.set_pixel_by_index(0, 0, 2).unwrap();   // red (index 2)
    s.set_pixel_by_index(3, 3, 16).unwrap();  // custom purple
    assert_eq!(s.get_pixel(0, 0).unwrap(), Color::new(255, 0, 0, 255));
    assert_eq!(s.get_pixel(3, 3).unwrap(), Color::new(128, 0, 255, 255));

    // Modify palette entry
    s.palette.set_color(16, Color::WHITE);
    s.set_pixel_by_index(0, 3, 16).unwrap();
    assert_eq!(s.get_pixel(0, 3).unwrap(), Color::WHITE);
    println!("  [3] Modify palette #16 → white, set pixel ✅");

    // Remove color
    s.palette.remove_color(5); // yellow
    assert_eq!(s.palette.len(), 16);
    println!("  [4] Remove color #5 → {} colors ✅\n", s.palette.len());
}

// ---- M2: mixed undo/redo ----

fn demo_m2_mixed_undo() {
    println!("━━━ M2: 混合操作 Undo/Redo ━━━");
    let mut s = Session::new("mixed".into(), 6, 6, Color::WHITE).unwrap();

    s.set_pixel(0, 0, Color::BLACK).unwrap();                // op1
    s.draw_line(1, 1, 4, 1, Color::BLACK).unwrap();          // op2
    s.draw_rect(2, 2, 2, 2, Color::BLACK, true).unwrap();    // op3
    s.draw_circle(4, 4, 1, Color::BLACK, true).unwrap();     // op4
    s.flood_fill(0, 5, Color::BLACK).unwrap();               // op5

    let info = s.history.history_info();
    println!("  [1] 5 operations → undo:{} redo:{}", info.undo_count, info.redo_count);

    // Undo all
    for i in 1..=5 {
        s.undo().unwrap();
        let info = s.history.history_info();
        println!("     ↩ undo #{i} → undo:{} redo:{}", info.undo_count, info.redo_count);
    }
    assert_eq!(s.get_pixel(0, 0).unwrap(), Color::WHITE);
    println!("  ✅ All undone → back to white");

    // Redo 3
    for i in 1..=3 {
        s.redo().unwrap();
        let info = s.history.history_info();
        println!("     ↪ redo #{i} → undo:{} redo:{}", info.undo_count, info.redo_count);
    }
    assert!(s.get_pixel(0, 0).unwrap() == Color::BLACK
         || s.get_pixel(1, 1).unwrap() == Color::BLACK);
    println!("  ✅ Redo 3 — state restored\n");
}

// =========================================================================
// ASCII renderer
// =========================================================================

fn print_canvas_ascii(session: &Session) {
    let w = session.canvas.width();
    let h = session.canvas.height();
    println!("  ┌{}┐", "──".repeat(w as usize));
    for y in 0..h {
        print!("  │");
        for x in 0..w {
            let c = session.get_pixel(x, y).unwrap();
            let ch = if c.a == 0 {
                '·'
            } else {
                match (c.r, c.g, c.b) {
                    (255, 204, 153) => '█',
                    (60, 30, 0)     => '@',
                    (80, 40, 20)    => '^',
                    (255, 0, 0)     => 'R',
                    (0, 255, 0)     => 'G',
                    (0, 0, 255)     => 'B',
                    (255, 255, 0)   => 'Y',
                    (0, 0, 0)       => '#',
                    (255, 255, 255) => ' ',
                    _               => '?',
                }
            };
            print!("{} ", ch);
        }
        println!("│");
    }
    println!("  └{}┘", "──".repeat(w as usize));
    let legend = "█=skin @=eye ^=hair #=black R=red G=green B=blue Y=yellow ·=transparent";
    println!("  {}", legend);
}
