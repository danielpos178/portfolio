use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::palette::COLOR_PRIMARY;

pub fn draw_pixel_workstation(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    if width < 200.0 || height < 150.0 {
        return;
    }

    ctx.save();

    // 1. Unified Background Panel Frame
    ctx.set_fill_style_str("#0B0E14");
    ctx.fill_rect(x, y, width, height);

    ctx.set_stroke_style_str("#262930");
    ctx.set_line_width(1.0);
    ctx.stroke_rect(x, y, width, height);

    // 2. Blooming Cherry Blossom Tree Canopy (Overhanging Directly Behind & Above Desk)
    let tree_cx = x + width * 0.5;
    let tree_cy = y + height * 0.35;

    // Tree Trunk (Rooted Ground Line)
    ctx.set_fill_style_str("#3D2314");
    ctx.fill_rect(tree_cx - 10.0, tree_cy - 40.0, 20.0, 70.0);
    ctx.fill_rect(tree_cx - 20.0, tree_cy, 12.0, 30.0);
    ctx.fill_rect(tree_cx + 8.0, tree_cy - 15.0, 16.0, 25.0);

    // Overhanging Canopy Clusters
    let clusters = [
        (tree_cx, tree_cy - 65.0, 55.0, "#FFA7C4"),
        (tree_cx - 45.0, tree_cy - 45.0, 40.0, "#FF85AD"),
        (tree_cx + 45.0, tree_cy - 50.0, 42.0, "#FF69B4"),
        (tree_cx - 20.0, tree_cy - 85.0, 35.0, "#FFC0CB"),
        (tree_cx + 25.0, tree_cy - 80.0, 38.0, "#FFA7C4"),
    ];

    for &(cx, cy, radius, color) in &clusters {
        ctx.set_fill_style_str(color);
        ctx.set_global_alpha(0.85);
        ctx.begin_path();
        ctx.arc(cx, cy, radius, 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }
    ctx.set_global_alpha(1.0);

    // 3. Grounded Computer Desk Scene (Grounded in Center of Container)
    let desk_w = (width * 0.85).min(280.0);
    let desk_h = 12.0;
    let desk_x = x + (width - desk_w) / 2.0;
    let desk_y = y + height - 40.0;

    // Wooden Desk Surface & Legs
    ctx.set_fill_style_str("#2A1B12");
    ctx.fill_rect(desk_x, desk_y, desk_w, desk_h);
    ctx.set_fill_style_str("#1C120C");
    ctx.fill_rect(desk_x + 12.0, desk_y + desk_h, 10.0, 28.0);
    ctx.fill_rect(desk_x + desk_w - 22.0, desk_y + desk_h, 10.0, 28.0);

    // Dual Monitors Setup
    let mon_w = (desk_w - 30.0) / 2.0;
    let mon_h = 52.0;

    let mon1_x = desk_x + 10.0;
    let mon1_y = desk_y - mon_h - 6.0;

    let mon2_x = mon1_x + mon_w + 10.0;
    let mon2_y = mon1_y;

    // Monitor Stands
    ctx.set_fill_style_str("#1E232A");
    ctx.fill_rect(mon1_x + mon_w / 2.0 - 5.0, desk_y - 6.0, 10.0, 6.0);
    ctx.fill_rect(mon2_x + mon_w / 2.0 - 5.0, desk_y - 6.0, 10.0, 6.0);

    // Outer Frames
    ctx.fill_rect(mon1_x - 2.0, mon1_y - 2.0, mon_w + 4.0, mon_h + 4.0);
    ctx.fill_rect(mon2_x - 2.0, mon2_y - 2.0, mon_w + 4.0, mon_h + 4.0);

    // Screen 1: Safety Orange CLI Terminal
    ctx.set_fill_style_str("#080500");
    ctx.fill_rect(mon1_x, mon1_y, mon_w, mon_h);

    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.set_font("9px 'Fira Code', monospace");
    ctx.fill_text("$ cargo run", mon1_x + 5.0, mon1_y + 14.0).unwrap_or(());
    ctx.fill_text("Compiling app...", mon1_x + 5.0, mon1_y + 26.0).unwrap_or(());
    ctx.fill_text("Finished in 0.2s", mon1_x + 5.0, mon1_y + 38.0).unwrap_or(());

    if (state.frame_count / 30) % 2 == 0 {
        ctx.fill_rect(mon1_x + 5.0, mon1_y + 42.0, 4.0, 6.0);
    }

    // Screen 2: Code Editor
    ctx.set_fill_style_str("#040810");
    ctx.fill_rect(mon2_x, mon2_y, mon_w, mon_h);

    ctx.set_fill_style_str("#3A90FF");
    ctx.set_font("9px 'Fira Code', monospace");
    ctx.fill_text("fn main() {", mon2_x + 5.0, mon2_y + 14.0).unwrap_or(());
    ctx.fill_text("  render_hero();", mon2_x + 5.0, mon2_y + 26.0).unwrap_or(());
    ctx.fill_text("}", mon2_x + 5.0, mon2_y + 38.0).unwrap_or(());

    // Ambient Screen Glow Highlights
    ctx.set_fill_style_str("rgba(255, 102, 0, 0.06)");
    ctx.fill_rect(mon1_x - 10.0, mon1_y - 10.0, mon_w + 20.0, mon_h + 20.0);

    ctx.set_fill_style_str("rgba(58, 144, 255, 0.06)");
    ctx.fill_rect(mon2_x - 10.0, mon2_y - 10.0, mon_w + 20.0, mon_h + 20.0);

    // Keyboard & Coffee Mug
    ctx.set_fill_style_str("#161920");
    ctx.fill_rect(desk_x + 35.0, desk_y - 5.0, 60.0, 4.0);

    // Coffee Mug
    ctx.set_fill_style_str("#E0E0E0");
    ctx.fill_rect(desk_x + desk_w - 30.0, desk_y - 8.0, 7.0, 8.0);

    // Steam
    let steam_offset = (state.frame_count as f64 * 0.1) % 12.0;
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.3)");
    ctx.fill_rect(desk_x + desk_w - 28.0, desk_y - 11.0 - steam_offset, 2.0, 3.0);

    ctx.restore();
}
