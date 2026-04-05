use std::time::Duration;

use gpui::{
    AppContext as _, Context, Corner, Entity, EventEmitter, InteractiveElement as _, IntoElement,
    ParentElement, Render, SharedString, Styled, Task, Window, div, prelude::FluentBuilder as _,
    px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _, Size,
    button::{Button, ButtonVariants as _},
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    slider::{Slider, SliderEvent, SliderState, SliderValue},
    v_flex,
};
use gpui_video::VideoPlayer;

use crate::assets::PlayerIcon;
use crate::time::format_duration;

pub enum ControlsEvent {
    SeekTo(Duration),
    SetVolume(f64),
    SetAudioTrack(i32),
    SetSubtitleTrack(Option<i32>),
}

impl EventEmitter<ControlsEvent> for ControlsOverlay {}

pub struct ControlsOverlay {
    player: Entity<VideoPlayer>,
    seek_slider: Entity<SliderState>,
    volume_slider: Entity<SliderState>,
    volume_hovered: bool,
    volume_hide_timer: Option<Task<()>>,
    seeking: bool,
    seek_settle_timer: Option<Task<()>>,
}

impl ControlsOverlay {
    pub fn new(player: Entity<VideoPlayer>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let seek_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(1000.0)
                .step(1.0)
                .default_value(0.0)
        });

        let volume_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(100.0)
        });

        cx.subscribe(&seek_slider, {
            let player = player.clone();
            move |this, _slider, event: &SliderEvent, cx| {
                let SliderEvent::Change(SliderValue::Single(value)) = event else {
                    return;
                };
                this.seeking = true;
                this.seek_settle_timer.take();
                let duration = player.read(cx).duration().unwrap_or(Duration::ZERO);
                let target = duration.mul_f32(*value / 1000.0);
                cx.emit(ControlsEvent::SeekTo(target));
            }
        })
        .detach();

        cx.subscribe(&volume_slider, {
            move |_this, _slider, event: &SliderEvent, cx| {
                let SliderEvent::Change(SliderValue::Single(value)) = event else {
                    return;
                };
                cx.emit(ControlsEvent::SetVolume(*value as f64 / 100.0));
            }
        })
        .detach();

        cx.subscribe(
            &player,
            |_this, _player, _event: &gpui_video::VideoEvent, cx| {
                cx.notify();
            },
        )
        .detach();

        Self {
            player,
            seek_slider,
            volume_slider,
            volume_hovered: false,
            volume_hide_timer: None,
            seeking: false,
            seek_settle_timer: None,
        }
    }

    fn keep_volume_visible(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.volume_hovered = true;
        self.volume_hide_timer.take();
        self.volume_hide_timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(500))
                .await;
            this.update(cx, |this, cx| {
                this.volume_hovered = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn sync_sliders(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let player = self.player.read(cx);
        let vol_value = (player.volume() * 100.0) as f32;

        if !self.seeking {
            let pos = player.position().unwrap_or(Duration::ZERO);
            let dur = player.duration().unwrap_or(Duration::from_secs(1));
            let seek_value = (pos.as_secs_f32() / dur.as_secs_f32() * 1000.0).clamp(0.0, 1000.0);
            self.seek_slider
                .update(cx, |s, cx| s.set_value(seek_value, window, cx));
        } else if self.seek_settle_timer.is_none() {
            self.seek_settle_timer = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                this.update(cx, |this, cx| {
                    this.seeking = false;
                    this.seek_settle_timer = None;
                    cx.notify();
                })
                .ok();
            }));
        }

        self.volume_slider
            .update(cx, |s, cx| s.set_value(vol_value, window, cx));
    }
}

impl Render for ControlsOverlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_sliders(window, cx);

        let player = self.player.read(cx);
        let state = player.state();
        let position = player.position().unwrap_or(Duration::ZERO);
        let duration = player.duration().unwrap_or(Duration::ZERO);
        let is_muted = player.is_muted();
        let is_looping = player.is_looping();
        let rate = player.playback_rate();
        let audio_tracks = player.audio_tracks();
        let current_audio = player.current_audio_track();
        let subtitle_tracks = player.subtitle_tracks();
        let current_subtitle = player.current_subtitle_track();
        let subtitles_off = current_subtitle.is_none();

        let is_playing = matches!(state, gpui_video::PlaybackState::Playing);

        let play_icon = if is_playing {
            PlayerIcon::PauseFill
        } else {
            PlayerIcon::PlayFill
        };

        let volume_icon = if is_muted {
            PlayerIcon::SpeakerXFill
        } else {
            PlayerIcon::SpeakerHighFill
        };

        let time_text: SharedString = format!(
            "{} / {}",
            format_duration(position),
            format_duration(duration)
        )
        .into();

        let speed_text: SharedString = format!("{rate:.2}x").into();

        let bg = cx.theme().background.opacity(0.9);
        let player_handle = self.player.clone();
        let this = cx.entity().clone();

        div()
            .absolute()
            .bottom(px(16.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(
                v_flex()
                    .max_w(px(620.))
                    .w_full()
                    .p_3()
                    .gap_1()
                    .rounded_xl()
                    .bg(bg)
                    .shadow_lg()
                    .child(Slider::new(&self.seek_slider).w_full().h(px(20.)))
                    .child(
                        h_flex()
                            .items_center()
                            .gap_1()
                            .child(
                                Button::new("play-pause")
                                    .icon(Icon::new(play_icon).with_size(Size::Medium))
                                    .ghost()
                                    .compact()
                                    .on_click({
                                        let player = player_handle.clone();
                                        move |_, _, cx| {
                                            player.update(cx, |p, cx| p.toggle_playback(cx));
                                        }
                                    }),
                            )
                            .child(
                                Button::new("stop")
                                    .icon(Icon::new(PlayerIcon::StopFill).with_size(Size::Medium))
                                    .ghost()
                                    .compact()
                                    .on_click({
                                        let player = player_handle.clone();
                                        move |_, _, cx| {
                                            player.update(cx, |p, cx| p.stop(cx));
                                        }
                                    }),
                            )
                            .child(
                                Button::new("skip-back")
                                    .icon(
                                        Icon::new(PlayerIcon::SkipBackFill).with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .on_click({
                                        let player = player_handle.clone();
                                        move |_, _, cx| {
                                            player.update(cx, |p, cx| {
                                                if let Some(pos) = p.position() {
                                                    p.seek(
                                                        pos.saturating_sub(Duration::from_secs(10)),
                                                        cx,
                                                    );
                                                }
                                            });
                                        }
                                    }),
                            )
                            .child(
                                Button::new("skip-forward")
                                    .icon(
                                        Icon::new(PlayerIcon::SkipForwardFill)
                                            .with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .on_click({
                                        let player = player_handle.clone();
                                        move |_, _, cx| {
                                            player.update(cx, |p, cx| {
                                                if let Some(pos) = p.position() {
                                                    p.seek(pos + Duration::from_secs(10), cx);
                                                }
                                            });
                                        }
                                    }),
                            )
                            .child(div().text_sm().mx_2().child(time_text))
                            .child(div().flex_1())
                            .child(div().text_sm().mx_1().child(speed_text))
                            .child(
                                Button::new("loop")
                                    .icon(
                                        Icon::new(PlayerIcon::ArrowsClockwiseFill)
                                            .with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .when(is_looping, |btn| btn.selected(true))
                                    .on_click({
                                        let player = player_handle.clone();
                                        move |_, _, cx| {
                                            player.update(cx, |p, cx| {
                                                let looping = p.is_looping();
                                                p.set_looping(!looping, cx);
                                            });
                                        }
                                    }),
                            )
                            .child({
                                let this = this.clone();
                                Button::new("audio-track")
                                    .icon(
                                        Icon::new(PlayerIcon::WaveformFill).with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .when(audio_tracks.len() <= 1, |btn| btn.disabled(true))
                                    .dropdown_menu_with_anchor(
                                        Corner::TopRight,
                                        move |menu, _, _| {
                                            audio_tracks.iter().fold(menu, |menu, track| {
                                                let label: SharedString = track
                                                    .language_name
                                                    .as_deref()
                                                    .or(track.language.as_deref())
                                                    .map(|lang| {
                                                        format!(
                                                            "Track {} — {lang}",
                                                            track.index + 1
                                                        )
                                                    })
                                                    .unwrap_or_else(|| {
                                                        format!("Track {}", track.index + 1)
                                                    })
                                                    .into();
                                                let is_current = current_audio == Some(track.index);
                                                let index = track.index;
                                                let this = this.clone();
                                                menu.item(
                                                    PopupMenuItem::new(label)
                                                        .checked(is_current)
                                                        .on_click(move |_, _, cx| {
                                                            this.update(cx, |_, cx| {
                                                                cx.emit(
                                                                    ControlsEvent::SetAudioTrack(
                                                                        index,
                                                                    ),
                                                                );
                                                            });
                                                        }),
                                                )
                                            })
                                        },
                                    )
                            })
                            .child({
                                let this = this.clone();
                                Button::new("subtitle-track")
                                    .icon(
                                        Icon::new(PlayerIcon::ClosedCaptioningFill)
                                            .with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .when(subtitle_tracks.is_empty(), |btn| btn.disabled(true))
                                    .dropdown_menu_with_anchor(
                                        Corner::TopRight,
                                        move |menu, _, _| {
                                            let this_off = this.clone();
                                            let menu = menu.item(
                                                PopupMenuItem::new("Disabled")
                                                    .checked(subtitles_off)
                                                    .on_click(move |_, _, cx| {
                                                        this_off.update(cx, |_, cx| {
                                                            cx.emit(
                                                                ControlsEvent::SetSubtitleTrack(
                                                                    None,
                                                                ),
                                                            );
                                                        });
                                                    }),
                                            );
                                            subtitle_tracks.iter().fold(menu, |menu, track| {
                                                let label: SharedString = track
                                                    .language_name
                                                    .as_deref()
                                                    .or(track.language.as_deref())
                                                    .map(|lang| {
                                                        format!(
                                                            "Track {} — {lang}",
                                                            track.index + 1
                                                        )
                                                    })
                                                    .unwrap_or_else(|| {
                                                        format!("Track {}", track.index + 1)
                                                    })
                                                    .into();
                                                let is_current =
                                                    current_subtitle == Some(track.index);
                                                let index = track.index;
                                                let this = this.clone();
                                                menu.item(
                                                    PopupMenuItem::new(label)
                                                        .checked(is_current)
                                                        .on_click(move |_, _, cx| {
                                                            this.update(cx, |_, cx| {
                                                                cx.emit(
                                                                    ControlsEvent::SetSubtitleTrack(
                                                                        Some(index),
                                                                    ),
                                                                );
                                                            });
                                                        }),
                                                )
                                            })
                                        },
                                    )
                            })
                            .child(
                                div()
                                    .id("volume-area")
                                    .relative()
                                    .child(
                                        Button::new("mute")
                                            .icon(Icon::new(volume_icon).with_size(Size::Medium))
                                            .ghost()
                                            .compact()
                                            .on_click({
                                                let player = player_handle.clone();
                                                move |_, _, cx| {
                                                    player.update(cx, |p, cx| p.toggle_mute(cx));
                                                }
                                            }),
                                    )
                                    .when(self.volume_hovered, |el| {
                                        el.child(
                                            div()
                                                .id("volume-popup")
                                                .absolute()
                                                .bottom(px(36.))
                                                .left_1_2()
                                                .ml(px(-18.))
                                                .p_2()
                                                .rounded_lg()
                                                .bg(bg)
                                                .shadow_md()
                                                .on_mouse_move(cx.listener(
                                                    |this, _, window, cx| {
                                                        this.keep_volume_visible(window, cx);
                                                    },
                                                ))
                                                .child(
                                                    Slider::new(&self.volume_slider)
                                                        .vertical()
                                                        .h(px(80.))
                                                        .w(px(20.)),
                                                ),
                                        )
                                    })
                                    .on_mouse_move(cx.listener(|this, _, window, cx| {
                                        this.keep_volume_visible(window, cx);
                                    })),
                            )
                            .child(
                                Button::new("fullscreen")
                                    .icon(
                                        Icon::new(PlayerIcon::CornersOutFill)
                                            .with_size(Size::Medium),
                                    )
                                    .ghost()
                                    .compact()
                                    .on_click(|_, window, _cx| {
                                        window.toggle_fullscreen();
                                    }),
                            ),
                    ),
            )
    }
}
