use std::time::Duration;

use gpui::{
    App, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Task, Window, div, prelude::FluentBuilder as _,
};
use gpui_video::{VideoEvent, VideoPlayer};

use crate::actions::*;
use crate::controls::{ControlsEvent, ControlsOverlay};

const HIDE_DELAY: Duration = Duration::from_secs(3);

pub struct PlayerView {
    player: Entity<VideoPlayer>,
    controls: Entity<ControlsOverlay>,
    focus_handle: FocusHandle,
    controls_visible: bool,
    hide_timer: Option<Task<()>>,
}

impl PlayerView {
    pub fn new(
        player: Entity<VideoPlayer>,
        controls: Entity<ControlsOverlay>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.subscribe(&player, |_this, _player, event: &VideoEvent, _cx| {
            log::info!("Video event: {event:?}");
        })
        .detach();

        cx.subscribe(
            &controls,
            |this, _controls, event: &ControlsEvent, cx| match event {
                ControlsEvent::SeekTo(pos) => {
                    let pos = *pos;
                    this.player.update(cx, |p, cx| p.seek(pos, cx));
                }
                ControlsEvent::SetVolume(vol) => {
                    let vol = *vol;
                    this.player.update(cx, |p, cx| p.set_volume(vol, cx));
                }
                ControlsEvent::SetAudioTrack(index) => {
                    let index = *index;
                    this.player.update(cx, |p, cx| p.set_audio_track(index, cx));
                }
                ControlsEvent::SetSubtitleTrack(index) => {
                    let index = *index;
                    this.player
                        .update(cx, |p, cx| p.set_subtitle_track(index, cx));
                }
            },
        )
        .detach();

        let focus_handle = cx.focus_handle();
        cx.focus_self(window);

        Self {
            player,
            controls,
            focus_handle,
            controls_visible: true,
            hide_timer: None,
        }
    }

    fn show_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.controls_visible = true;
        self.hide_timer.take();

        self.hide_timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(HIDE_DELAY).await;
            this.update(cx, |this, cx| {
                this.controls_visible = false;
                cx.notify();
            })
            .ok();
        }));

        cx.notify();
    }
}

impl Focusable for PlayerView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for PlayerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let player = self.player.clone();

        div()
            .track_focus(&self.focus_handle(cx))
            .key_context("Player")
            .size_full()
            .bg(gpui::black())
            .child(self.player.clone())
            .when(self.controls_visible, |d| d.child(self.controls.clone()))
            .on_mouse_move(cx.listener(|this, _, window, cx| {
                this.show_controls(window, cx);
            }))
            .on_action({
                let player = player.clone();
                move |_: &TogglePlayback, _, cx| {
                    player.update(cx, |p, cx| p.toggle_playback(cx));
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &SeekForward, _, cx| {
                    player.update(cx, |p, cx| {
                        if let Some(pos) = p.position() {
                            p.seek(pos + Duration::from_secs(10), cx);
                        }
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &SeekBackward, _, cx| {
                    player.update(cx, |p, cx| {
                        if let Some(pos) = p.position() {
                            p.seek(pos.saturating_sub(Duration::from_secs(10)), cx);
                        }
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &VolumeUp, _, cx| {
                    player.update(cx, |p, cx| {
                        let vol = (p.volume() + 0.05).min(1.0);
                        p.set_volume(vol, cx);
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &VolumeDown, _, cx| {
                    player.update(cx, |p, cx| {
                        let vol = (p.volume() - 0.05).max(0.0);
                        p.set_volume(vol, cx);
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &ToggleMute, _, cx| {
                    player.update(cx, |p, cx| p.toggle_mute(cx));
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &ToggleLoop, _, cx| {
                    player.update(cx, |p, cx| {
                        let looping = p.is_looping();
                        p.set_looping(!looping, cx);
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &SpeedUp, _, cx| {
                    player.update(cx, |p, cx| {
                        let rate = (p.playback_rate() + 0.25).min(4.0);
                        p.set_playback_rate(rate, cx);
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &SpeedDown, _, cx| {
                    player.update(cx, |p, cx| {
                        let rate = (p.playback_rate() - 0.25).max(0.25);
                        p.set_playback_rate(rate, cx);
                    });
                }
            })
            .on_action({
                let player = player.clone();
                move |_: &SpeedReset, _, cx| {
                    player.update(cx, |p, cx| p.set_playback_rate(1.0, cx));
                }
            })
            .on_action(|_: &ToggleFullscreen, window, _cx| {
                window.toggle_fullscreen();
            })
            .on_action(|_: &Quit, _, cx| {
                cx.quit();
            })
    }
}
