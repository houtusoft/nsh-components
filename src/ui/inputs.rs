//! 输入预设组合。基础输入控件（Input、Textarea、InputGroup、Field、Label）直接复用 `nsh-longbridge`。

use nsh_core::{ReturnKeyType, prelude::*};
use nsh_longbridge::{
    IconName, InputGroupAlign, InputGroupElement, icon, input, input_group, input_group_addon,
    input_group_button,
};

/// 基于 `nsh-longbridge::InputGroup` 的搜索框预设：内置前置搜索图标与输入非空时的清除按钮。
pub fn search_field(
    query: Signal<String>,
    placeholder: impl Into<SharedString>,
    on_submit: impl Fn(String) + 'static,
    on_clear: impl Fn() + 'static,
) -> InputGroupElement {
    let placeholder = placeholder.into();
    let on_clear = std::rc::Rc::new(on_clear);
    input_group()
        .child(
            input_group_addon()
                .align(InputGroupAlign::InlineStart)
                .child(icon().name(IconName::Search)),
        )
        .child(
            input()
                .placeholder(placeholder.clone())
                .accessibility_label(placeholder)
                .return_key_type(ReturnKeyType::Search)
                .value(move || Some(SharedString::from(query.get())))
                .on_change(move |value: &String| query.set(value.clone()))
                .on_submit(move |value: &String| on_submit(value.clone())),
        )
        .child(when(
            move || !query.get().is_empty(),
            move || {
                let on_clear = on_clear.clone();
                input_group_addon().align(InputGroupAlign::InlineEnd).child(
                    input_group_button()
                        .icon_only(true)
                        .icon(IconName::X)
                        .accessibility_label("清除搜索")
                        .on_press(move |_: &_| {
                            query.set(String::new());
                            on_clear();
                        }),
                )
            },
        ))
}
