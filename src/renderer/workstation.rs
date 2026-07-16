use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::palette::{COLOR_CHERRY, COLOR_PRIMARY};

pub fn draw_falling_petals(ctx: &CanvasRenderingContext2d, state: &AppState) {
    ctx.save();

    for p in &state.petals {
        ctx.save();
        ctx.translate(p.x, p.y).unwrap_or(());
        ctx.rotate(p.rotation).unwrap_or(());

        // Cherry blossom petal shape (oval/ellipse)
        ctx.set_fill_style_str(COLOR_CHERRY);
        ctx.set_global_alpha(0.75);
        ctx.begin_path();
        ctx.ellipse(0.0, 0.0, p.size, p.size * 0.6, 0.0, 0.0, 6.28).unwrap_or(());
        ctx.fill();

        ctx.restore();
    }

    ctx.restore();
}

pub fn draw_pixel_workstation(ctx: &CanvasRenderingContext2d, state: &AppState, x: f64, y: f64, width: f64, height: f64) {
    if width < 280.0 || height < 200.0 {
        return;
    }

    ctx.save();

    // 1. Pixel Art Blooming Cherry Blossom Tree (Background Right)
    let tree_x = x + width * 0.65;
    let tree_y = y + height * 0.45;

    // Tree Trunk
    ctx.set_fill_style_str("#3D2314");
    ctx.fill_rect(tree_x - 12.0, tree_y - 80.0, 24.0, 100.0);
    ctx.fill_rect(tree_x - 24.0, tree_y - 20.0, 16.0, 40.0);
    ctx.fill_rect(tree_x + 8.0, tree_y - 40.0, 20.0, 30.0);

    // Cherry Blossom Foliage (Layered Pixel Clusters)
    let clusters = [
        (tree_x, tree_y - 120.0, 60.0, "#FFA7C4"),
        (tree_x - 35.0, tree_y - 95.0, 45.0, "#FF85AD"),
        (tree_x + 35.0, tree_y - 100.0, 50.0, "#FF69B4"),
        (tree_x - 15.0, tree_y - 145.0, 40.0, "#FFC0CB"),
        (tree_x + 20.0, tree_y - 140.0, 42.0, "#FFA7C4"),
    ];

    for &(cx, cy, radius, color) in &clusters {
        ctx.set_fill_style_str(color);
        ctx.set_global_alpha(0.85);
        ctx.begin_path();
        ctx.arc(cx, cy, radius, 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }

    // 2. Cozy Pixel Workstation Desk & Equipment
    let desk_y = y + height - 50.0;
    let desk_w = width * 0.85;
    let desk_x = x + (width - desk_w) / 2.0;

    // Wooden Desk Surface
    ctx.set_global_alpha(1.0);
    ctx.set_fill_style_str("#2A1B12");
    ctx.fill_rect(desk_x, desk_y, desk_w, 12.0);
    ctx.set_fill_style_str("#1C120C");
    ctx.fill_rect(desk_x + 10.0, desk_y + 12.0, 10.0, 38.0);
    ctx.fill_rect(desk_x + desk_w - 20.0, desk_y + 12.0, 10.0, 38.0);

    // Dual Glowing Monitors
    let mon1_w = 90.0;
    let mon1_h = 60.0;
    let mon1_x = desk_x + 30.0;
    let mon1_y = desk_y - mon1_h - 8.0;

    let mon2_w = 90.0;
    let mon2_h = 60.0;
    let mon2_x = mon1_x + mon1_w + 15.0;
    let mon2_y = mon1_y;

    // Monitor Stands
    ctx.set_fill_style_str("#1E232A");
    ctx.fill_rect(mon1_x + mon1_w / 2.0 - 6.0, desk_y - 8.0, 12.0, 8.0);
    ctx.fill_rect(mon2_x + mon2_w / 2.0 - 6.0, desk_y - 8.0, 12.0, 8.0);

    // Monitor Frames
    ctx.fill_rect(mon1_x - 3.0, mon1_y - 3.0, mon1_w + 6.0, mon1_h + 6.0);
    ctx.fill_rect(mon2_x - 3.0, mon2_y - 3.0, mon2_w + 6.0, mon2_h + 6.0);

    // Screen 1: Neon Orange CLI Screen
    ctx.set_fill_style_str("#080500");
    ctx.fill_rect(mon1_x, mon1_y, mon1_w, mon1_h);

    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.set_font("8px monospace");
    ctx.fill_text("$ cargo run --release", mon1_x + 6.0, mon1_y + 14.0).unwrap_or(());
    ctx.fill_text("Compiling portfolio...", mon1_x + 6.0, mon1_y + 26.0).unwrap_or(());
    ctx.fill_text("Finished in 0.35s", mon1_x + 6.0, mon1_y + 38.0).unwrap_or(());

    // Blinking Cursor on Screen 1
    if (state.frame_count / 30) % 2 == 0 {
        ctx.fill_rect(mon1_x + 6.0, mon1_y + 44.0, 5.0, 7.0);
    }

    // Screen 2: Code Editor / Visual Graph
    ctx.set_fill_style_str("#040810");
    ctx.fill_rect(mon2_x, mon2_y, mon2_w, mon2_h);

    ctx.set_fill_style_str("#3A90FF");
    ctx.fill_text("fn render_frame() {", mon2_x + 6.0, mon2_y + 14.0).unwrap_or(());
    ctx.fill_text("  draw_petals();", mon2_x + 6.0, mon2_y + 26.0).unwrap_or(());
    ctx.fill_text("  swap_buffers();", mon2_x + 6.0, mon2_y + 38.0).unwrap_or(());
    ctx.fill_text("}", mon2_x + 6.0, mon2_y + 50.0).unwrap_or(());

    // Screen Ambient Glows
    ctx.set_fill_style_str("rgba(255, 107, 0, 0.08)");
    ctx.fill_rect(mon1_x - 15.0, mon1_y - 15.0, mon1_w + 30.0, mon1_h + 30.0);

    ctx.set_fill_style_str("rgba(58, 144, 255, 0.08)");
    ctx.fill_rect(mon2_x - 15.0, mon2_y - 15.0, mon2_w + 30.0, mon2_h + 30.0);

    // Keyboard & Coffee Mug
    ctx.set_fill_style_str("#161920");
    ctx.fill_rect(desk_x + 60.0, desk_y - 6.0, 70.0, 5.0);

    // Coffee Mug
    ctx.set_fill_style_str("#E0E0E0");
    ctx.fill_rect(desk_x + 150.0, desk_y - 10.0, 8.0, 10.0);

    // Rising Pixel Steam
    let steam_offset = (state.frame_count as f64 * 0.1) % 15.0;
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.4)");
    ctx.fill_rect(desk_x + 153.0, desk_y - 14.0 - steam_offset, 2.0, 3.0);

    ctx.restore();
}
