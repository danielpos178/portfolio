use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

pub fn draw_and_update_workstation_particles(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    ctx.save();

    let desk_y = y + height * 0.70;
    let cup_x = x + width * 0.70;
    let cup_y = desk_y - 18.0;

    // Coffee Steam Particles
    let t = state.frame_count;
    ctx.set_fill_style_str("rgba(255, 255, 255, 0.25)");
    for i in 0..3 {
        let sy = cup_y - 4.0 - (((t + i * 20) % 60) as f64 * 0.5);
        let sx = cup_x + 7.0 + (((t + i * 15) as f64 * 0.08).sin() * 4.0);
        let size = 2.0 + (((t + i * 20) % 60) as f64 * 0.05);
        ctx.begin_path();
        ctx.arc(sx, sy, size, 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }

    // Falling Sakura Petals from Cherry Blossom Window
    ctx.set_fill_style_str("rgba(255, 183, 197, 0.65)");
    for i in 0..8 {
        let px = x + ((i * 45 + (t / 2) as usize) % width as usize) as f64;
        let py = y + ((i * 30 + (t / 3) as usize) % (height * 0.7) as usize) as f64;
        let p_size = 2.5 + (i % 3) as f64 * 0.8;
        ctx.begin_path();
        ctx.ellipse(px, py, p_size, p_size * 0.6, (t as f64 * 0.03 + i as f64), 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }

    ctx.restore();
}
