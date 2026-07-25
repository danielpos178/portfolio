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
    if width < 180.0 || height < 140.0 {
        return;
    }

    ctx.save();

    // 1. Spreading Pink Cherry Blossom Tree Canopy (Overhanging Directly Above Desk)
    let tree_cx = x + width * 0.5;
    let tree_cy = y + height * 0.38;

    // Tree Trunk
    ctx.set_fill_style_str("#3D2314");
    ctx.fill_rect(tree_cx - 8.0, tree_cy - 20.0, 16.0, 60.0);
    ctx.fill_rect(tree_cx - 16.0, tree_cy + 10.0, 10.0, 25.0);
    ctx.fill_rect(tree_cx + 6.0, tree_cy, 12.0, 20.0);

    // Overhanging Canopy Clusters
    let clusters = [
        (tree_cx, tree_cy - 45.0, 50.0, "#FFA7C4"),
        (tree_cx - 40.0, tree_cy - 30.0, 36.0, "#FF85AD"),
        (tree_cx + 40.0, tree_cy - 32.0, 38.0, "#FF69B4"),
        (tree_cx - 18.0, tree_cy - 60.0, 30.0, "#FFC0CB"),
        (tree_cx + 20.0, tree_cy - 58.0, 32.0, "#FFA7C4"),
    ];

    for &(cx, cy, radius, color) in &clusters {
        ctx.set_fill_style_str(color);
        ctx.set_global_alpha(0.85);
        ctx.begin_path();
        ctx.arc(cx, cy, radius, 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }
    ctx.set_global_alpha(1.0);

    // 2. Falling Pixel-Petal Details
    let petals = [
        (tree_cx - 25.0, tree_cy + 15.0 + (state.frame_count as f64 * 0.3) % 40.0, 2.0),
        (tree_cx + 15.0, tree_cy + 5.0 + (state.frame_count as f64 * 0.4) % 45.0, 2.5),
        (tree_cx - 5.0, tree_cy + 25.0 + (state.frame_count as f64 * 0.25) % 35.0, 2.0),
        (tree_cx + 30.0, tree_cy + 18.0 + (state.frame_count as f64 * 0.35) % 40.0, 2.0),
    ];

    ctx.set_fill_style_str("#FFA7C4");
    for &(px, py, size) in &petals {
        ctx.fill_rect(px, py, size, size);
    }

    // 3. Grounded Developer Desk Setup (Positioned Directly Beneath Canopy)
    let desk_w = (width * 0.85).min(260.0);
    let desk_h = 10.0;
    let desk_x = x + (width - desk_w) / 2.0;
    let desk_y = y + height - 25.0;

    // Wooden Desk Surface & Legs
    ctx.set_fill_style_str("#2A1B12");
    ctx.fill_rect(desk_x, desk_y, desk_w, desk_h);
    ctx.set_fill_style_str("#1C120C");
    ctx.fill_rect(desk_x + 12.0, desk_y + desk_h, 8.0, 15.0);
    ctx.fill_rect(desk_x + desk_w - 20.0, desk_y + desk_h, 8.0, 15.0);

    // Developer Chair with Straw Hat Hanging on Back
    let chair_x = desk_x - 18.0;
    let chair_y = desk_y - 28.0;
    ctx.set_fill_style_str("#1C2026");
    ctx.fill_rect(chair_x, chair_y, 14.0, 38.0);
    ctx.fill_rect(chair_x - 4.0, chair_y + 16.0, 22.0, 6.0);

    // Straw Hat Detail resting on chair back
    ctx.set_fill_style_str("#E5C158");
    ctx.fill_rect(chair_x - 2.0, chair_y - 6.0, 18.0, 6.0);
    ctx.set_fill_style_str("#C29B38");
    ctx.fill_rect(chair_x + 2.0, chair_y - 10.0, 10.0, 4.0);

    // Dual Monitors Setup Sitting Directly Under Canopy
    let mon_w = (desk_w - 30.0) / 2.0;
    let mon_h = 48.0;

    let mon1_x = desk_x + 12.0;
    let mon1_y = desk_y - mon_h - 4.0;

    let mon2_x = mon1_x + mon_w + 8.0;
    let mon2_y = mon1_y;

    // Monitor Stands
    ctx.set_fill_style_str("#1E232A");
    ctx.fill_rect(mon1_x + mon_w / 2.0 - 4.0, desk_y - 4.0, 8.0, 4.0);
    ctx.fill_rect(mon2_x + mon_w / 2.0 - 4.0, desk_y - 4.0, 8.0, 4.0);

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
        ctx.fill_rect(mon1_x + 5.0, mon1_y + 40.0, 4.0, 5.0);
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
    ctx.set_fill_style_str("rgba(255, 102, 0, 0.05)");
    ctx.fill_rect(mon1_x - 8.0, mon1_y - 8.0, mon_w + 16.0, mon_h + 16.0);

    ctx.set_fill_style_str("rgba(58, 144, 255, 0.05)");
    ctx.fill_rect(mon2_x - 8.0, mon2_y - 8.0, mon_w + 16.0, mon_h + 16.0);

    // Keyboard & Coffee Mug
    ctx.set_fill_style_str("#161920");
    ctx.fill_rect(desk_x + 30.0, desk_y - 4.0, 50.0, 3.0);

    // Small Potted Plant on Desk (Green Leaves & Terracotta Pot)
    let plant_x = desk_x + desk_w - 38.0;
    ctx.set_fill_style_str("#B25329"); // Terracotta pot
    ctx.fill_rect(plant_x, desk_y - 8.0, 7.0, 8.0);
    ctx.set_fill_style_str("#27C93F"); // Green leaves
    ctx.fill_rect(plant_x - 2.0, desk_y - 13.0, 11.0, 5.0);

    // Reading Glasses on Desk
    ctx.set_stroke_style_str("#D1D5DB");
    ctx.set_line_width(1.0);
    ctx.stroke_rect(desk_x + 88.0, desk_y - 5.0, 6.0, 4.0);
    ctx.stroke_rect(desk_x + 96.0, desk_y - 5.0, 6.0, 4.0);

    // Coffee Mug
    ctx.set_fill_style_str("#E0E0E0");
    ctx.fill_rect(desk_x + desk_w - 22.0, desk_y - 7.0, 6.0, 7.0);

    // Steam
    let steam_offset = (state.frame_count as f64 * 0.1) % 10.0;
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.3)");
    ctx.fill_rect(desk_x + desk_w - 20.0, desk_y - 10.0 - steam_offset, 2.0, 2.5);

    ctx.restore();
}
