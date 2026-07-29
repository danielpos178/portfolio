pub mod ambient;
pub mod desk;
pub mod hardware;
pub mod interactive;
pub mod particles;
pub mod props;

use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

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
    ambient::draw_ambient_lighting_sky(ctx, state, x, y, width, height);
    desk::draw_pixel_desk_environment(ctx, state, x, y, width, height);
    hardware::draw_pixel_hardware_setup(ctx, state, x, y, width, height);
    props::draw_interactive_workstation_props(ctx, state, x, y, width, height);
    particles::draw_and_update_workstation_particles(ctx, state, x, y, width, height);
    interactive::draw_workstation_prop_tooltips(ctx, state, x, y, width, height);
    ctx.restore();
}
