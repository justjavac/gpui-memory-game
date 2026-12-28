// Disable command line from opening on release mode
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assets;
mod colors;
mod components;
mod memory_game;
mod styled;
mod utils;

#[cfg(test)]
mod integration_tests;

use assets::Assets;
use gpui::prelude::*;
use gpui::{App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowKind, WindowOptions};
use gpui::{actions, px, size};
use memory_game::MemoryGame;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

actions!(gpui_memory_game, [Quit, Open, CloseWindow]);

fn main() {
  #[cfg(target_os = "windows")]
  unsafe {
    use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    let _ = AttachConsole(ATTACH_PARENT_PROCESS);
  }

  let app = gpui_platform::application().with_assets(Assets);

  app.run(|cx| {
    // The key name `secondary` can be used as platform specific behavior,
    // on MacOS it is translated to the `cmd` modifier,
    // on all other platforms it is translated to the `control` modifier.
    match KeyBinding::load("secondary-w", Box::new(Quit), None, false, None, cx) {
      Ok(binding) => cx.bind_keys([binding]),
      Err(error) => eprintln!("failed to bind secondary-w: {error}"),
    }
    cx.on_window_closed(|cx, _window_id| {
      if cx.windows().is_empty() {
        cx.quit();
      }
    })
    .detach();

    cx.on_action(quit);
    cx.activate(true);

    let titlebar = TitlebarOptions {
      title: Some("Memory Match Game".into()),
      ..Default::default()
    };
    let min_size = size(px(560.0), px(720.0));
    let bounds = Bounds::centered(None, min_size, cx);
    let options = WindowOptions {
      window_bounds: Some(WindowBounds::Windowed(bounds)),
      window_min_size: Some(min_size),
      titlebar: Some(titlebar),
      kind: WindowKind::Normal,
      #[cfg(target_os = "linux")]
      window_background: gpui::WindowBackgroundAppearance::Transparent,
      #[cfg(target_os = "linux")]
      window_decorations: Some(gpui::WindowDecorations::Client),
      ..Default::default()
    };
    cx.open_window(options, |_window, cx| cx.new(|_cx| MemoryGame::new()))
      .detach_and_log_err(cx);
  });
}

fn quit(_: &Quit, cx: &mut App) {
  cx.quit();
}
