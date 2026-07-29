use web_sys::CanvasRenderingContext2d;
use crate::engine::state::{AppState, MonitorScreenMode};
use crate::renderer::palette::COLOR_PRIMARY;

pub fn draw_pixel_hardware_setup(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    ctx.save();

    let mon_w = (width * 0.55).min(260.0);
    let mon_h = (height * 0.50).min(180.0);
    let mon_x = x + (width - mon_w) / 2.0 - 20.0;
    let mon_y = y + height * 0.20;

    // Monitor Outer Bezel & Stand
    ctx.set_fill_style_str("#111319");
    ctx.fill_rect(mon_x, mon_y, mon_w, mon_h);
    ctx.set_stroke_style_str("#2A2E3D");
    ctx.set_line_width(2.0);
    ctx.stroke_rect(mon_x, mon_y, mon_w, mon_h);

    // Stand Base
    let stand_w = 40.0;
    let stand_x = mon_x + (mon_w - stand_w) / 2.0;
    ctx.set_fill_style_str("#1B1E2B");
    ctx.fill_rect(stand_x, mon_y + mon_h, stand_w, 18.0);

    // Screen Inner Display Box
    let scr_x = mon_x + 8.0;
    let scr_y = mon_y + 8.0;
    let scr_w = mon_w - 16.0;
    let scr_h = mon_h - 16.0;

    ctx.set_fill_style_str("#08090D");
    ctx.fill_rect(scr_x, scr_y, scr_w, scr_h);

    // Dynamic Display Modes
    match state.monitor_screen_mode {
        MonitorScreenMode::MatrixCode => {
            ctx.set_font("10px 'Fira Code', monospace");
            ctx.set_fill_style_str("#00FF66");
            let t = state.frame_count;
            ctx.fill_text("01010101 101010", scr_x + 10.0, scr_y + 20.0 + ((t * 2) % 60) as f64).unwrap_or(());
            ctx.fill_text("fn main() { WASM }", scr_x + 10.0, scr_y + 45.0).unwrap_or(());
        }
        MonitorScreenMode::TerminalBuild => {
            ctx.set_font("10px 'Silkscreen', monospace");
            ctx.set_fill_style_str(COLOR_PRIMARY);
            ctx.fill_text("$ cargo build --release", scr_x + 10.0, scr_y + 24.0).unwrap_or(());
            ctx.set_fill_style_str("#00F0FF");
            ctx.fill_text("   Finished `release` target", scr_x + 10.0, scr_y + 48.0).unwrap_or(());
        }
        MonitorScreenMode::RetroWaveform => {
            ctx.set_stroke_style_str("#FF007F");
            ctx.set_line_width(1.5);
            ctx.begin_path();
            for i in 0..(scr_w as usize / 10) {
                let px = scr_x + (i * 10) as f64;
                let py = scr_y + scr_h / 2.0 + ((state.frame_count as f64 * 0.1 + i as f64).sin() * 15.0);
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.stroke();
        }
        MonitorScreenMode::GlitchArt => {
            ctx.set_fill_style_str("rgba(0, 240, 255, 0.4)");
            ctx.fill_rect(scr_x + 10.0, scr_y + 15.0, scr_w - 20.0, 8.0);
            ctx.set_fill_style_str("rgba(255, 0, 127, 0.4)");
            ctx.fill_rect(scr_x + 15.0, scr_y + 35.0, scr_w - 30.0, 12.0);
        }
    }

    // Studio Monitor Speakers (Left & Right of CRT Monitor)
    let spk_w = 22.0;
    let spk_h = 44.0;
    let spk_y = mon_y + mon_h - spk_h;

    // Left Speaker
    ctx.set_fill_style_str("#141622");
    ctx.fill_rect(mon_x - 30.0, spk_y, spk_w, spk_h);
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.begin_path();
    ctx.arc(mon_x - 19.0, spk_y + 28.0, 6.0, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    // Right Speaker
    ctx.set_fill_style_str("#141622");
    ctx.fill_rect(mon_x + mon_w + 8.0, spk_y, spk_w, spk_h);
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.begin_path();
    ctx.arc(mon_x + mon_w + 19.0, spk_y + 28.0, 6.0, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    // Mechanical Keyboard & RGB Mousepad on Desk
    let kbd_x = mon_x + (mon_w - 90.0) / 2.0;
    let kbd_y = mon_y + mon_h + 12.0;

    // RGB Mousepad
    ctx.set_fill_style_str("#0A0B10");
    ctx.fill_rect(kbd_x - 20.0, kbd_y - 4.0, 160.0, 32.0);
    ctx.set_stroke_style_str(if (state.frame_count / 20) % 2 == 0 { "#00F0FF" } else { "#FF007F" });
    ctx.set_line_width(1.0);
    ctx.stroke_rect(kbd_x - 20.0, kbd_y - 4.0, 160.0, 32.0);

    // Mechanical Keyboard Body & Keycaps
    ctx.set_fill_style_str("#1F2430");
    ctx.fill_rect(kbd_x, kbd_y, 90.0, 22.0);
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_rect(kbd_x + 4.0, kbd_y + 4.0, 82.0, 14.0);

    ctx.restore();
}
