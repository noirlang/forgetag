#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use forgetag::ui::{
    assets::{load_embedded_fonts, Assets},
    root::ForgetagApp,
};
use gpui::{px, size, App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions};

fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            load_embedded_fonts(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            let task = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(640.0), px(480.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("forgetag".into()),
                        ..Default::default()
                    }),
                    app_id: Some("com.noirlang.forgetag".into()),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| ForgetagApp::new(window, cx)),
            );
            cx.spawn(async move |cx| match task.await {
                Ok(handle) => {
                    cx.update(|cx| {
                        cx.activate(true);
                        let _ = handle.update(cx, |_, window, _| {
                            window.activate_window();
                        });
                    });
                }
                Err(err) => {
                    eprintln!("[forgetag] failed to open window: {:#}", err);
                }
            })
            .detach();
        });
}
