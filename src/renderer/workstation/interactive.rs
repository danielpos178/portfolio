use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::Rect;
use crate::renderer::palette::COLOR_PRIMARY;

pub fn draw_workstation_prop_tooltips(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    _x: f64,
    _y: f64,
    _width: f64,
    _height: f64,
) {
    let Some(prop_name) = state.hovered_pixel_prop else {
        return;
    };

    ctx.save();

    let (tx, ty) = state.prop_tooltip_pos;
    let tooltip_rect = Rect::new(tx + 12.0, ty - 24.0, prop_name.len() as f64 * 8.0 + 16.0, 24.0);

    ctx.set_fill_style_str("#0D0E15");
    ctx.fill_rect(tooltip_rect.x, tooltip_rect.y, tooltip_rect.width, tooltip_rect.height);
    ctx.set_stroke_style_str(COLOR_PRIMARY);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(tooltip_rect.x, tooltip_rect.y, tooltip_rect.width, tooltip_rect.height);

    ctx.set_font("10px 'Silkscreen', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text(prop_name, tooltip_rect.x + 8.0, tooltip_rect.y + 16.0).unwrap_or(());

    ctx.restore();
}
