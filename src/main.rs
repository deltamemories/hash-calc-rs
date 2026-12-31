pub mod hasher;

use gpui::prelude::*;
use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, MouseButton, ParentElement,
    PathPromptOptions, QuitMode, Render, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, relative, rgb, size,
};
use gpui_platform::application;
use std::path::PathBuf;

struct BrowseBlock {
    selected_path: Option<PathBuf>,
}

impl BrowseBlock {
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
}

impl Render for BrowseBlock {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .child(label)
    }
}

struct GenerateBlock;

impl Render for GenerateBlock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .child("Generate Hash")
                    .on_mouse_down(
                        MouseButton::Left,
                        // TODO: listener
                        cx.listener(|this, _event, _window, cx| {}),
                    ),
            )
    }
}

struct ResultBlock;

impl Render for ResultBlock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .child("time elapsed: -s"),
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
                            .child("HASH"),
                    ),
            )
    }
}

struct CompareBlock;

impl Render for CompareBlock {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                            .child("Paste your hash here to compare with generated"),
                    ),
            )
    }
}

struct MainView {
    browse_block: Entity<BrowseBlock>,
}

impl MainView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            browse_block: cx.new(|_| BrowseBlock {
                selected_path: None,
            }),
        }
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
            .child(self.browse_block.clone())
            .child(cx.new(|_| GenerateBlock {}))
            .child(cx.new(|_| ResultBlock {}))
            .child(cx.new(|_| CompareBlock {}))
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
