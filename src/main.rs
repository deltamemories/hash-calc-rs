pub mod hasher;
pub mod theme;

use gpui::prelude::*;
use gpui::{
    App, AppContext, Bounds, Context, IntoElement, MouseButton, ParentElement, PathPromptOptions,
    QuitMode, Render, Styled, TaskExt, Window, WindowBounds, WindowOptions, div, px, relative, rgb,
    size,
};
use gpui_platform::application;
use std::path::PathBuf;

struct MainView {
    selected_path: Option<PathBuf>,
    hash: Option<String>,
    elapsed: Option<f64>,
    hash_to_comparison: Option<String>,
    is_hashing: bool,
}

impl MainView {
    fn new(_cx: &mut Context<Self>) -> Self {
        Self {
            selected_path: None,
            hash: None,
            elapsed: None,
            hash_to_comparison: None,
            is_hashing: false,
        }
    }

    fn open_picker(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });

        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = receiver.await else {
                return;
            };

            let Some(path) = paths.pop() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.selected_path = Some(path);
                cx.notify();
            });
        })
        .detach();
    }

    fn generate_hash(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.selected_path.clone() else {
            return;
        };
        if self.is_hashing {
            return;
        }

        self.is_hashing = true;
        cx.notify();

        let executor = cx.background_executor().clone();
        cx.spawn(async move |this, cx| {
            let result = executor
                .spawn(async move {
                    let start = std::time::Instant::now();
                    let hash = hasher::hash_sha256(&path);
                    return (hash, start.elapsed().as_secs_f64());
                })
                .await;

            let _ = this.update(cx, |this, cx| {
                this.is_hashing = false;
                match result {
                    (Ok(hash), secs) => {
                        this.hash = Some(hash);
                        this.elapsed = Some(secs);
                    }

                    (Err(_), _) => {
                        this.hash = None;
                        this.elapsed = None;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn render_browse(&self, cx: &Context<Self>) -> impl IntoElement {
        let label = match &self.selected_path {
            Some(path) => path.display().to_string(),
            None => "Nothing selected".to_string(),
        };

        div()
            .w_full()
            .h(relative(0.25))
            .flex()
            .items_center()
            .justify_start()
            .gap_3()
            .bg(rgb(0x5a5a5a))
            .border_1()
            .px_2()
            .border_color(rgb(0x808080))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .bg(rgb(0x707070))
                    .border_1()
                    .border_color(rgb(0x909090))
                    .child("Browse")
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _event, _window, cx| this.open_picker(cx)),
                    )
                    .cursor_pointer(),
            )
            .child(div().w_full().truncate().child(label))
    }

    fn render_generate(&self, cx: &Context<Self>) -> impl IntoElement {
        let btn_text = if self.is_hashing {
            "Hashing..."
        } else {
            "Generate Hash"
        };

        div()
            .w_full()
            .h(relative(0.25))
            .flex()
            .items_center()
            .justify_start()
            .gap_3()
            .bg(rgb(0x5a5a5a))
            .border_1()
            .px_2()
            .border_color(rgb(0x808080))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .bg(rgb(0x707070))
                    .border_1()
                    .border_color(rgb(0x909090))
                    .child(btn_text)
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _event, _window, cx| this.generate_hash(cx)),
                    ),
            )
    }

    fn render_result(&self) -> impl IntoElement {
        let elapsed_text = match self.elapsed {
            Some(secs) => format!("{:.3} secs", secs),
            None => "".to_string(),
        };

        let hash_text = self.hash.as_deref().unwrap_or("").to_string();

        div()
            .w_full()
            .h(relative(0.25))
            .flex()
            .flex_col()
            .items_center()
            .justify_start()
            .gap_3()
            .bg(rgb(0x5a5a5a))
            .border_1()
            .px_2()
            .border_color(rgb(0x808080))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_start()
                    .gap_3()
                    .px_2()
                    .child(div().text_2xl().child("Generated Hash"))
                    .child(elapsed_text),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_start()
                    .gap_3()
                    .px_2()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_start()
                            .justify_start()
                            .px_2()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x101010))
                            .bg(rgb(0x808080))
                            .child(div().w_full().truncate().child(hash_text)),
                    ),
            )
    }

    fn render_comparison(&self) -> impl IntoElement {
        div()
            .w_full()
            .h(relative(0.25))
            .flex()
            .flex_col()
            .items_center()
            .justify_start()
            .gap_3()
            .bg(rgb(0x5a5a5a))
            .border_1()
            .px_2()
            .border_color(rgb(0x808080))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_start()
                    .gap_3()
                    .px_2()
                    .child(div().text_2xl().child("Your Hash")),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_start()
                    .gap_3()
                    .px_2()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_start()
                            .justify_start()
                            .px_2()
                            .py_2()
                            .border_1()
                            .border_color(rgb(0x101010))
                            .bg(rgb(0x808080))
                            .child(div().w_full().truncate().child("Paste your hash here to compare with generated")),
                    ),
            )
    }
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x505050))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(self.render_browse(cx))
            .child(self.render_generate(cx))
            .child(self.render_result())
            .child(self.render_comparison())
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(MainView::new),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
