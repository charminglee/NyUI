use super::*;
use crate::components::{FormField, InputEvent, InputState, Surface, TextArea, TextInput, TextareaState};
use crate::gpui::assets::IconName;
use crate::gpui::test::TestWindowExt as _;
use crate::gpui::{self, Context, Focusable as _, Render, Role, TestAppContext, div, point, px};
use crate::tests::fixture;

struct Fields {
    line:     Entity<InputState>,
    area:     Entity<TextareaState>,
    disabled: bool,
    changes:  [usize; 2],
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(460.))
            .gap(px(12.))
            .child(
                FormField::new(
                    "标题",
                    TextInput::new(&self.line)
                        .leading_icon(IconName::Search)
                        .trailing("字")
                        .disabled(self.disabled),
                )
                .label_width(px(80.)),
            )
            .child(
                FormField::new(
                    "正文",
                    TextArea::new(&self.area)
                        .surface(Surface::Inverse)
                        .height(px(128.))
                        .disabled(self.disabled),
                )
                .stacked()
                .help("可换行"),
            )
    }
}

#[gpui::test]
fn fields_emit_input_events_and_respect_disabled_while_focused(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|window, cx: &mut Context<Fields>| {
        let line = cx.new(|cx| InputState::new(window, cx).placeholder("标题"));
        let area = cx.new(|cx| TextareaState::new(window, cx));
        cx.subscribe(&line, |view, _, event: &InputEvent, _| {
            if matches!(event, InputEvent::Change) {
                view.changes[0] += 1;
            }
        })
        .detach();
        cx.subscribe(&area, |view, _, event: &InputEvent, _| {
            if matches!(event, InputEvent::Change) {
                view.changes[1] += 1;
            }
        })
        .detach();
        Fields {
            line,
            area,
            disabled: false,
            changes: [0; 2],
        }
    });
    let (line, area) = cx.update(|_, cx| (view.read(cx).line.clone(), view.read(cx).area.clone()));
    let line_id = ("text-input", line.entity_id());
    let area_id = ("text-area", area.entity_id());
    cx.update(|window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(line_id).role(), Some(Role::TextInput));
        assert_eq!(window.find(line_id).bounds().size.height, px(36.));
        assert_eq!(window.find(area_id).role(), Some(Role::MultilineTextInput));
        assert_eq!(window.find(area_id).bounds().size.height, px(128.));
        window.click_at(line_id, point(px(3.), px(10.)), cx);
        assert!(line.focus_handle(cx).is_focused(window));
        window.input("标题", cx);
        assert_eq!(line.read(cx).value().as_ref(), "标题");
        window.click(area_id, cx);
        assert!(area.focus_handle(cx).is_focused(window));
        window.input("a", cx);
        window.press("enter", cx);
        window.input("b", cx);
        assert_eq!(area.read(cx).value().as_ref(), "a\nb");
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        assert!(view.read(cx).changes.iter().all(|count| *count > 0));
        view.update(cx, |fields, cx| {
            fields.disabled = true;
            cx.notify();
        });
        window.render_frame(cx);
        assert!(!line.read(cx).is_editable());
        assert!(!area.read(cx).is_editable());
        window.input("x", cx);
        window.press("backspace", cx);
        window.blur(cx);
        window.click(line_id, cx);
        assert!(!line.focus_handle(cx).is_focused(window));
        window.click(area_id, cx);
        assert!(!area.focus_handle(cx).is_focused(window));
        assert_eq!(line.read(cx).value().as_ref(), "标题");
        assert_eq!(area.read(cx).value().as_ref(), "a\nb");
    });
}

struct EditorView(CodeDocument);

impl Render for EditorView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        CodeEditor::new(&mut self.0, "代码", cx).height(px(168.))
    }
}

#[gpui::test]
fn theme_switch_recolors_live_editor_ranges_without_resetting_selection(cx: &mut TestAppContext) {
    fixture::init(cx);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut doc = CodeDocument::new(window, cx);
        doc.input()
            .update(cx, |state, cx| state.set_value("x=中文", window, cx));
        doc.set_highlights([(0..1, SyntaxKind::Property), (2..8, SyntaxKind::String)]);
        EditorView(doc)
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        let input = view.read(cx).0.input().clone();
        let id = ("code-editor", input.entity_id());
        assert_eq!(window.find(id).label(), Some("代码"));
        input.focus_handle(cx).focus(window, cx);
        input.update(cx, |state, cx| state.set_selected_range(0..0, cx));
        window.input("_", cx);
        input.update(cx, |state, cx| state.set_selected_range(3..9, cx));
        let before = ThemeManager::current(cx);
        ThemeManager::switch_to(&"dark".into(), cx).unwrap();
        window.render_frame(cx);
        let after = ThemeManager::current(cx);
        let doc = &view.read(cx).0;
        assert!(doc.applied.ptr_eq(&Rc::downgrade(&after)));
        assert_ne!(
            SyntaxKind::String.style(&before).color,
            SyntaxKind::String.style(&after).color
        );
        assert_eq!(doc.layers[&SyntaxKind::String].get_ranges(cx), vec![3..9]);
        assert_eq!(doc.layers[&SyntaxKind::Property].get_ranges(cx), vec![1..2]);
        assert_eq!(input.read(cx).selected_value().as_ref(), "中文");
        assert!(input.focus_handle(cx).is_focused(window));
        window.press("ctrl-z", cx);
        assert_eq!(input.read(cx).value().as_ref(), "x=中文");
    });
}
