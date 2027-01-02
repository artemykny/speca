/// Dispatch only the selected case, so unused inputs never get constructed.
#[doc(hidden)]
#[macro_export]
macro_rules! __render_cases {
    ($($($preview:ident)::+ $(($($input:expr),* $(,)?))?),+ $(,)?) => {
        |host, window, cx| {
            let previews: &'static [$crate::RenderStory<_>] = &[
                $(|host, window, cx| $($preview)::+(host, window, cx $($(, $input)*)?)),+
            ];
            previews[host.story.case](host, window, cx)
        }
    };
}

/// Pair each case of a view with a preview or a call with extra inputs.
/// Storyboard supplies the host, window and context before those inputs.
#[macro_export]
macro_rules! view {
    (
        $name:expr, $icon:expr, $description:expr,
        $($case:literal => $($preview:ident)::+ $(($($input:expr),* $(,)?))?),+ $(,)?
    ) => {
        $crate::Story::view(
            $name, $icon, $description,
            $crate::__render_cases!($($($preview)::+ $(($($input),*))?),+),
        ).cases(&[$($case),+])
    };
}

/// Pair each scenario step with its preview and outgoing choices.
///
/// `"Step" => preview(input), [("Action", 1)];` calls
/// `preview(host, window, cx, input)` when the step is selected.
/// Omit the parentheses for an existing preview with no extra inputs.
/// Choice targets are zero-based step indices. Use `[]` for an ending.
#[macro_export]
macro_rules! scenario {
    (
        $name:expr, $icon:expr, $description:expr,
        $(
            $step:expr => $($preview:ident)::+ $(($($input:expr),* $(,)?))?, $choices:expr
        );+ $(;)?
    ) => {
        $crate::Story::scenario(
            $name,
            $icon,
            $description,
            $crate::__render_cases!($($($preview)::+ $(($($input),*))?),+),
            &$crate::Scenario::new([$(($step, &$choices)),+]),
        )
    };
}
