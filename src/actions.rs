use gpui::{App, KeyBinding, actions};

actions!(
    fastplay,
    [
        TogglePlayback,
        SeekForward,
        SeekBackward,
        VolumeUp,
        VolumeDown,
        ToggleMute,
        ToggleLoop,
        SpeedUp,
        SpeedDown,
        SpeedReset,
        ToggleFullscreen,
        Quit,
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("space", TogglePlayback, Some("Player")),
        KeyBinding::new("right", SeekForward, Some("Player")),
        KeyBinding::new("left", SeekBackward, Some("Player")),
        KeyBinding::new("up", VolumeUp, Some("Player")),
        KeyBinding::new("down", VolumeDown, Some("Player")),
        KeyBinding::new("m", ToggleMute, Some("Player")),
        KeyBinding::new("l", ToggleLoop, Some("Player")),
        KeyBinding::new("]", SpeedUp, Some("Player")),
        KeyBinding::new("[", SpeedDown, Some("Player")),
        KeyBinding::new("backspace", SpeedReset, Some("Player")),
        KeyBinding::new("f", ToggleFullscreen, Some("Player")),
        KeyBinding::new("f11", ToggleFullscreen, Some("Player")),
        KeyBinding::new("q", Quit, Some("Player")),
    ]);
}
