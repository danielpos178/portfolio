use web_sys::CanvasRenderingContext2d;
use crate::engine::state::{AppState, VinylAudioTrack};
use crate::renderer::palette::COLOR_PRIMARY;

pub fn draw_interactive_workstation_props(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    ctx.save();

    let desk_y = y + height * 0.70;

    // 1. Vinyl Record Player (Left Desk)
    let vinyl_x = x + 30.0;
    let vinyl_y = desk_y - 28.0;
    ctx.set_fill_style_str("#141620");
    ctx.fill_rect(vinyl_x, vinyl_y, 44.0, 28.0);
    ctx.set_stroke_style_str("#374151");
    ctx.stroke_rect(vinyl_x, vinyl_y, 44.0, 28.0);

    // Spinning Vinyl Disc
    let disc_cx = vinyl_x + 18.0;
    let disc_cy = vinyl_y + 14.0;
    ctx.set_fill_style_str("#090A0F");
    ctx.begin_path();
    ctx.arc(disc_cx, disc_cy, 11.0, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    let disc_color = if state.vinyl_audio_track != VinylAudioTrack::Off { COLOR_PRIMARY } else { "#4B5563" };
    ctx.set_fill_style_str(disc_color);
    ctx.begin_path();
    ctx.arc(disc_cx, disc_cy, 3.5, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    // 2. Sleeping Cyber-Cat (Right Desk)
    let cat_x = x + width - 75.0;
    let cat_y = desk_y - 20.0;

    ctx.set_fill_style_str("#262235");
    ctx.begin_path();
    ctx.arc(cat_x + 16.0, cat_y + 10.0, 14.0, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    // Wiggling Ears
    let ear_offset = if state.cat_ear_wiggle_ticks > 0 { ((state.frame_count / 4) % 2) as f64 * 2.0 } else { 0.0 };
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.begin_path();
    ctx.move_to(cat_x + 6.0, cat_y + 2.0 - ear_offset);
    ctx.line_to(cat_x + 12.0, cat_y + 8.0);
    ctx.line_to(cat_x + 4.0, cat_y + 10.0);
    ctx.fill();

    // Purring Sound Ripple Rings
    if state.cat_purr_ticks > 0 {
        ctx.set_stroke_style_str("rgba(255, 102, 0, 0.4)");
        ctx.set_line_width(1.0);
        let radius = 14.0 + (90 - state.cat_purr_ticks) as f64 * 0.25;
        ctx.begin_path();
        ctx.arc(cat_x + 16.0, cat_y + 10.0, radius, 0.0, 6.28).unwrap_or(());
        ctx.stroke();
    }

    // 3. Steaming Coffee Cup (Center-Right Desk)
    let cup_x = x + width * 0.70;
    let cup_y = desk_y - 18.0;
    ctx.set_fill_style_str("#F3F4F6");
    ctx.fill_rect(cup_x, cup_y, 14.0, 18.0);
    ctx.set_fill_style_str("#4B2810");
    ctx.fill_rect(cup_x + 2.0, cup_y + 2.0, 10.0, 4.0);

    ctx.restore();

    draw_neon_wall_sign(ctx, state, x, y, width, height);
}

pub fn draw_neon_wall_sign(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    _height: f64,
) {
    if !state.is_neon_sign_on {
        return;
    }

    ctx.save();
    let sign_x = x + width * 0.15;
    let sign_y = y + 25.0;

    let flicker = if (state.frame_count / 12) % 7 == 0 { 0.5 } else { 1.0 };
    ctx.set_global_alpha(flicker);

    ctx.set_shadow_color("rgba(255, 0, 127, 0.7)");
    ctx.set_shadow_blur(14.0);

    ctx.set_font("11px 'Silkscreen', monospace");
    ctx.set_fill_style_str("#FF007F");
    ctx.fill_text("[ PORTFOLIO.WASM ]", sign_x, sign_y).unwrap_or(());

    ctx.restore();
}
