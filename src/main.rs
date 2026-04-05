mod actions;
mod assets;
mod controls;
mod player;
mod time;

use std::env;

use gpui::{AppContext as _, Bounds, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, Theme, ThemeMode};
use gpui_video::{VideoPlayer, VideoSource};

use crate::assets::Assets;
use crate::controls::ControlsOverlay;
use crate::player::PlayerView;

fn main() {
    let path = env::args()
        .nth(1)
        .expect("Usage: fastplay <video-file-or-url>");

    env_logger::init();

    gpui_video::init().expect("Failed to initialize GStreamer");

    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);
            actions::bind_keys(cx);

            let bounds = Bounds::centered(None, size(px(1280.), px(720.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |window, cx| {
                    let source = if path.contains("://") {
                        VideoSource::Uri(path.parse().expect("invalid URL"))
                    } else {
                        VideoSource::File(path.clone().into())
                    };

                    let player = cx.new(|cx| {
                        let mut p =
                            VideoPlayer::new(window, cx).expect("Failed to create video player");
                        p.load(source, window, cx);
                        p
                    });

                    let controls = cx.new(|cx| ControlsOverlay::new(player.clone(), window, cx));

                    let view = cx.new(|cx| PlayerView::new(player, controls, window, cx));

                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .unwrap();

            cx.activate(true);
        });
}
