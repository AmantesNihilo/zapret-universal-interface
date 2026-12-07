use crate::models::LayoutOrientation;
use tauri::{AppHandle, LogicalSize, Manager, Size};

const LANDSCAPE: (f64, f64) = (1120.0, 620.0);

pub fn apply_layout(app: &AppHandle, _saved_layout: &LayoutOrientation) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };

    // Keep old saved orientation values readable; the new shell is always horizontal.
    let scale = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|monitor| {
            let work_area = monitor
                .work_area()
                .size
                .to_logical::<f64>(monitor.scale_factor());
            (work_area.width / LANDSCAPE.0)
                .min(work_area.height / LANDSCAPE.1)
                .min(1.0)
        })
        .filter(|scale| *scale > 0.0)
        .unwrap_or(1.0);
    let size = Size::Logical(LogicalSize::new(
        (LANDSCAPE.0 * scale).floor(),
        (LANDSCAPE.1 * scale).floor(),
    ));

    window
        .set_min_size(None::<Size>)
        .map_err(|error| error.to_string())?;
    window
        .set_max_size(None::<Size>)
        .map_err(|error| error.to_string())?;
    window.set_size(size).map_err(|error| error.to_string())?;
    window
        .set_min_size(Some(size))
        .map_err(|error| error.to_string())?;
    window
        .set_max_size(Some(size))
        .map_err(|error| error.to_string())?;
    window.center().map_err(|error| error.to_string())
}
